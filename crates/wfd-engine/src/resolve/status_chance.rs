//! Status chance and proc weights (00 E-8, E-9; 02 §4.6-§4.7). Owner: T13.

use wfd_model::{DamageVec, N_ST, StatusSet, StatusType};

/// E-8: `SC = ((SC0 + SC0+)·(1 + ΣSC_rel) + ΣSC_abs)·M_sc` per pellet. T13.
pub fn status_chance(sc0: f64, sc_base_add: f64, sc_rel: f64, sc_abs: f64, m_sc: f64) -> f64 {
    ((sc0 + sc_base_add) * (1.0 + sc_rel) + sc_abs) * m_sc
}

/// E-9: `w_s = q_s·[s not immune] / Σ_u q_u·[u not immune]` over the quantized composition (D-024), per status
/// type. T13.
///
/// 02 E-2.13: only the types that have a status take part (TRU, FIN, CIN excluded), a negative q_t counts as 0
/// (`q⁺_t = max(0, q_t)`), and a zero denominator (every type immune, or no status type) gives no rolled proc (all
/// weights 0).
pub fn proc_weights(q: &DamageVec, immune: StatusSet) -> [f64; N_ST] {
    let mut w = [0.0; N_ST];
    let mut total = 0.0;
    for &s in StatusType::ALL {
        let Some(t) = s.damage_type() else {
            continue; // MIC, KND, LIF: no damage type, never rolled
        };
        if immune.has(s) {
            continue;
        }
        let x = q[t.index()].max(0.0);
        w[s.index()] = x;
        total += x;
    }
    if total > 0.0 {
        for x in w.iter_mut() {
            *x /= total;
        }
    } else {
        w = [0.0; N_ST];
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e_8_status_chance() {
        // ((0.26 + 0)·(1 + 0.9) + 0.1)·1 = 0.594
        assert!((status_chance(0.26, 0.0, 0.9, 0.1, 1.0) - 0.594).abs() < 1e-12);
    }
}
