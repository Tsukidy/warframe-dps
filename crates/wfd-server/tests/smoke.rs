//! Smoke test of the binary (work-breakdown.md T11 acceptance `cargo test -p wfd-server --test smoke`): spawns
//! `warframe-dps --no-browser --port 0`, reads the printed URL (server-api.md §1.2 step 5) and requests `/api/meta`
//! (`app_id = "warframe-dps"`); a second instance started on the first one's port finds it and exits 0 (§1.2 step 4).
//!
//! The server loads the embedded bundle at startup (`GameData::embedded`), which is T04's: those two tests are ignored
//! until T04 is merged. The binary's path up to data loading (command line, configuration, logging, `--bundle`) runs
//! now: a `--bundle` file that does not load stops the server with exit 1 and the file's name. Each run uses a
//! throw-away data directory and configuration directory, so the user's files are never read or written.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// Kills the server when the test ends, also on failure.
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wfd-server-smoke-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn command(dir: &std::path::Path, args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_warframe-dps"));
    c.args(args)
        .arg("--data-dir")
        .arg(dir.join("data"))
        .env("XDG_CONFIG_HOME", dir.join("config"))
        .env("WFD_IMAGES_FETCH", "false")
        .env("WFD_OPEN_BROWSER", "false")
        .env_remove("WFD_PORT")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    c
}

/// Spawns the server and returns it with the `host:port` of its startup line.
fn start(dir: &std::path::Path) -> (Server, String) {
    let child = command(dir, &["--no-browser", "--port", "0"])
        .spawn()
        .expect("spawn warframe-dps");
    let mut server = Server(child);
    let line = first_line(server.0.stdout.take().unwrap());
    assert!(line.starts_with("warframe-dps "), "{line:?}");
    assert!(line.contains(" (data "), "{line:?}");
    let url = line
        .split_whitespace()
        .find(|w| w.starts_with("http://"))
        .unwrap_or_else(|| panic!("no URL in {line:?}"));
    let host = url
        .strip_prefix("http://")
        .and_then(|u| u.strip_suffix('/'))
        .unwrap_or_else(|| panic!("URL {url:?} is not http://host:port/"));
    assert!(host.starts_with("127.0.0.1:"), "{host}");
    assert_ne!(host, "127.0.0.1:0");
    (server, host.to_owned())
}

fn first_line(stdout: impl Read + Send + 'static) -> String {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let _ = BufReader::new(stdout).read_line(&mut line);
        let _ = tx.send(line);
    });
    rx.recv_timeout(Duration::from_secs(60))
        .expect("no startup line within 60 s")
}

/// Plain HTTP/1.1 GET; returns the status code and the body.
fn get(host: &str, path: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(host).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("response");
    let (head, body) = response.split_once("\r\n\r\n").expect("headers");
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .expect("status line");
    (status, body.to_owned())
}

#[test]
#[ignore = "T04: the server loads the embedded bundle (GameData::embedded) at startup"]
fn binary_prints_its_url_and_answers() {
    let dir = scratch("meta");
    let (_server, host) = start(&dir);
    let (status, body) = get(&host, "/api/meta");
    assert_eq!(status, 200, "{body}");
    let body: serde_json::Value = serde_json::from_str(&body).expect("JSON body");
    assert_eq!(body["app_id"], "warframe-dps");
    assert_eq!(body["api_version"], 1);
    assert_eq!(body["config"]["images_fetch"], false);
    // The frontend (or its placeholder) is served at /.
    let (status, page) = get(&host, "/");
    assert_eq!(status, 200);
    assert!(page.contains("<html"), "{page}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "T04: the server loads the embedded bundle (GameData::embedded) at startup"]
fn second_instance_finds_the_first_and_exits() {
    let dir = scratch("second");
    let (_server, host) = start(&dir);
    let port = host.rsplit_once(':').unwrap().1.to_owned();
    let out = command(&dir, &["--no-browser", "--port", &port])
        .output()
        .expect("run a second warframe-dps");
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("already running") && stdout.contains(&format!("http://{host}/")),
        "{stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// server-api.md §1.2 step 2: `--bundle FILE` forces one file, and a file that does not load is an error (exit 1,
/// the file named on stderr), not a fallback to another bundle. Needs no game data.
#[test]
fn a_bundle_that_does_not_load_stops_the_server() {
    let dir = scratch("bad-bundle");
    let missing = dir.join("wfdata-missing-00000000.bin");
    let out = command(
        &dir,
        &[
            "--no-browser",
            "--port",
            "0",
            "--bundle",
            missing.to_str().unwrap(),
        ],
    )
    .stderr(Stdio::piped())
    .output()
    .expect("run warframe-dps");
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "no banner: {out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("warframe-dps: ") && stderr.contains("wfdata-missing-00000000.bin"),
        "{stderr}"
    );
    // Logging was initialised before the data: the log file is in the data directory.
    assert!(dir.join("data/logs").is_dir(), "{stderr}");
    let _ = std::fs::remove_dir_all(&dir);
}
