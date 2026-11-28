//! Binding and the browser (server-api.md §1.2 steps 4 and 6). Owner: T11.
//!
//! [`bind`] binds `127.0.0.1:<port>` (or the `--listen` address) and, for loopback, `[::1]:<port>` when IPv6 is
//! available. When the port is taken it asks `GET /api/meta` on it: an answer with `app_id = "warframe-dps"` means
//! another instance runs there ([`Bound::OtherInstance`]: the caller opens the browser on it and exits 0); otherwise
//! the next [`PORT_FALLBACKS`] ports are tried, then an OS-assigned port. Port 0 binds an OS-assigned port at once.
//! The probe is a plain HTTP/1.1 request over TCP, so no proxy setting of the environment can redirect it.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Ports tried after a taken first port (server-api.md §1.2 step 4).
pub const PORT_FALLBACKS: u16 = 10;

/// Time allowed for the single-instance probe (connect, request, response).
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(2);

/// The result of [`bind`].
#[derive(Debug)]
pub enum Bound {
    /// The server's listeners: the main one first (its address is the URL), then `[::1]` on the same port when bound.
    Listening(Vec<TcpListener>),
    /// Another instance answers on the first port; its URL.
    OtherInstance(String),
}

/// `http://<addr>/` (IPv6 in brackets).
pub fn url(addr: SocketAddr) -> String {
    format!("http://{addr}/")
}

/// The address the banner prints and the browser opens for a bound address (server-api.md §1.2 steps 5, 6): an
/// unspecified address (`--listen 0.0.0.0`, `--listen ::`) is reached through loopback, `127.0.0.1` (`[::1]` for
/// `::`, which may be IPv6-only); any other address is itself.
pub fn browse_addr(addr: SocketAddr) -> SocketAddr {
    match addr.ip() {
        IpAddr::V4(ip) if ip.is_unspecified() => {
            SocketAddr::new(Ipv4Addr::LOCALHOST.into(), addr.port())
        }
        IpAddr::V6(ip) if ip.is_unspecified() => {
            SocketAddr::new(Ipv6Addr::LOCALHOST.into(), addr.port())
        }
        _ => addr,
    }
}

/// Binds the listeners of server-api.md §1.2 step 4 (module doc).
pub async fn bind(port: u16, listen: Option<IpAddr>) -> io::Result<Bound> {
    let ip = listen.unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST));
    let main = if port == 0 {
        TcpListener::bind((ip, 0)).await?
    } else {
        match TcpListener::bind((ip, port)).await {
            Ok(l) => l,
            Err(e) if e.kind() == io::ErrorKind::AddrInUse => {
                let probe_ip = if ip.is_unspecified() {
                    IpAddr::V4(Ipv4Addr::LOCALHOST)
                } else {
                    ip
                };
                let taken = SocketAddr::new(probe_ip, port);
                if probe_instance(taken).await {
                    return Ok(Bound::OtherInstance(url(taken)));
                }
                fallback(ip, port).await?
            }
            Err(e) => return Err(e),
        }
    };
    let bound_port = main.local_addr()?.port();
    let mut listeners = vec![main];
    if listen.is_none()
        && let Ok(v6) = TcpListener::bind((IpAddr::V6(Ipv6Addr::LOCALHOST), bound_port)).await
    {
        listeners.push(v6);
    }
    Ok(Bound::Listening(listeners))
}

async fn fallback(ip: IpAddr, port: u16) -> io::Result<TcpListener> {
    for p in (1..=PORT_FALLBACKS).filter_map(|i| port.checked_add(i)) {
        if let Ok(l) = TcpListener::bind((ip, p)).await {
            return Ok(l);
        }
    }
    TcpListener::bind((ip, 0)).await
}

/// Whether a warframe-dps server answers `GET /api/meta` at `addr` (`app_id = "warframe-dps"`).
pub async fn probe_instance(addr: SocketAddr) -> bool {
    tokio::time::timeout(PROBE_TIMEOUT, probe(addr))
        .await
        .ok()
        .and_then(Result::ok)
        .is_some_and(|body| answers_as_warframe_dps(&body))
}

async fn probe(addr: SocketAddr) -> io::Result<String> {
    let mut s = TcpStream::connect(addr).await?;
    s.write_all(
        format!("GET /api/meta HTTP/1.1\r\nHost: {addr}\r\nAccept: application/json\r\nConnection: close\r\n\r\n")
            .as_bytes(),
    )
    .await?;
    let mut buf = Vec::new();
    s.take(1 << 20).read_to_end(&mut buf).await?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// The response of a probe names this application: a 200 whose JSON body has `app_id = "warframe-dps"`.
fn answers_as_warframe_dps(response: &str) -> bool {
    let Some((head, body)) = response.split_once("\r\n\r\n") else {
        return false;
    };
    let ok = head.split_whitespace().nth(1) == Some("200");
    let app_id = serde_json::from_str::<serde_json::Value>(body.trim())
        .ok()
        .and_then(|v| v.get("app_id").and_then(|a| a.as_str().map(str::to_owned)));
    ok && match app_id {
        Some(id) => id == "warframe-dps",
        // A chunked body does not parse as one JSON value; look for the field itself.
        None => body.contains(r#""app_id":"warframe-dps""#),
    }
}

/// Opens the browser on `url` (`webbrowser`, which honours `$BROWSER`); a failure is logged, not fatal (§1.2 step 6).
pub async fn open_browser(url: String) {
    let res =
        tokio::task::spawn_blocking(move || webbrowser::open(&url).map_err(|e| (url, e))).await;
    if let Ok(Err((url, e))) = res {
        tracing::warn!(%url, %e, "could not open the browser");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fake HTTP server that answers every request with `body` (status 200).
    async fn fake_server(body: &'static str) -> (SocketAddr, tokio::task::JoinHandle<()>) {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        let task = tokio::spawn(async move {
            while let Ok((mut s, _)) = l.accept().await {
                let mut buf = [0u8; 1024];
                let _ = s.read(&mut buf).await;
                let reply = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
                    body.len()
                );
                let _ = s.write_all(reply.as_bytes()).await;
            }
        });
        (addr, task)
    }

    fn port_of(b: &Bound) -> u16 {
        match b {
            Bound::Listening(ls) => ls[0].local_addr().unwrap().port(),
            Bound::OtherInstance(u) => panic!("other instance at {u}"),
        }
    }

    #[test]
    fn probe_responses() {
        assert!(answers_as_warframe_dps(
            "HTTP/1.1 200 OK\r\ncontent-length: 25\r\n\r\n{\"app_id\":\"warframe-dps\"}"
        ));
        assert!(answers_as_warframe_dps(
            "HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n19\r\n{\"app_id\":\"warframe-dps\"}\r\n0\r\n\r\n"
        ));
        assert!(!answers_as_warframe_dps(
            "HTTP/1.1 200 OK\r\n\r\n{\"app_id\":\"other\"}"
        ));
        assert!(!answers_as_warframe_dps(
            "HTTP/1.1 501 Not Implemented\r\n\r\n{\"app_id\":\"warframe-dps\"}"
        ));
        assert!(!answers_as_warframe_dps("garbage"));
    }

    /// `--listen 0.0.0.0` / `::` print and open a loopback URL (§1.2 step 5), other addresses themselves.
    #[test]
    fn unspecified_addresses_are_browsed_through_loopback() {
        let b = |s: &str| browse_addr(s.parse().unwrap()).to_string();
        assert_eq!(b("0.0.0.0:7878"), "127.0.0.1:7878");
        assert_eq!(b("[::]:7878"), "[::1]:7878");
        assert_eq!(b("127.0.0.2:7878"), "127.0.0.2:7878");
        assert_eq!(b("192.168.1.20:7878"), "192.168.1.20:7878");
        assert_eq!(b("[::1]:7879"), "[::1]:7879");
    }

    /// A second instance finds the first on the port and does not bind (§1.2 step 4).
    #[tokio::test]
    async fn second_instance_detects_the_first() {
        let (addr, task) = fake_server(r#"{"app_id":"warframe-dps","api_version":1}"#).await;
        match bind(addr.port(), None).await.unwrap() {
            Bound::OtherInstance(u) => assert_eq!(u, format!("http://127.0.0.1:{}/", addr.port())),
            Bound::Listening(ls) => panic!("bound {:?}", ls[0].local_addr()),
        }
        task.abort();
    }

    /// A port taken by something else: the next ports, then an OS-assigned one (§1.2 step 4).
    #[tokio::test]
    async fn taken_port_falls_back_to_the_next_ones() {
        let (addr, task) = fake_server(r#"{"app_id":"someone-else"}"#).await;
        let b = bind(addr.port(), None).await.unwrap();
        let p = port_of(&b);
        assert_ne!(p, addr.port());
        let next = u32::from(addr.port()) + 1..=u32::from(addr.port()) + u32::from(PORT_FALLBACKS);
        // Another process may hold every next port; then the OS assigns one.
        if !next.contains(&u32::from(p)) {
            eprintln!("note: fell back to an OS-assigned port {p}");
        }
        task.abort();
        // A silent listener (accepts, never answers) is not an instance either; the probe times out.
        let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = silent.local_addr().unwrap().port();
        assert!(!probe_instance(SocketAddr::from(([127, 0, 0, 1], port))).await);
        assert_ne!(port_of(&bind(port, None).await.unwrap()), port);
    }

    #[tokio::test]
    async fn port_zero_binds_an_os_assigned_port_and_ipv6_loopback() {
        let b = bind(0, None).await.unwrap();
        let Bound::Listening(ls) = &b else {
            panic!("listening expected")
        };
        let a = ls[0].local_addr().unwrap();
        assert!(a.ip().is_loopback() && a.is_ipv4() && a.port() != 0);
        for l in &ls[1..] {
            let v6 = l.local_addr().unwrap();
            assert_eq!(
                (v6.ip(), v6.port()),
                (IpAddr::V6(Ipv6Addr::LOCALHOST), a.port())
            );
        }
        // An explicit --listen address binds only that address.
        let b = bind(0, Some("127.0.0.1".parse().unwrap())).await.unwrap();
        let Bound::Listening(ls) = b else {
            panic!("listening expected")
        };
        assert_eq!(ls.len(), 1);
        assert!(url(ls[0].local_addr().unwrap()).starts_with("http://127.0.0.1:"));
    }
}
