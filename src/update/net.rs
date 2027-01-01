//! Metered connection detection (M4): reads Windows' connection cost so a background update never spends a data allowance.

/// Cost flags that mean a link may be metered: fixed data plan, variable, over or near the limit, congested, roaming.
const METERED: u32 = 2 | 4 | 0x10000 | 0x20000 | 0x40000 | 0x80000;

/// Whether a connection cost bitmask (`NLM_CONNECTION_COST*`) says downloading by itself would spend the user's data.
pub(crate) fn cost_is_metered(cost: u32) -> bool {
    cost & METERED != 0
}

/// True when an internet-connected link this session has reports a metered cost (Windows Settings > Network > Metered).
pub(crate) fn metered_connection() -> bool {
    use windows::Win32::Networking::NetworkListManager::{INetworkConnectionCost, INetworkListManager, NetworkListManager};
    use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
    use windows::core::Interface;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        // Cost unknown (COM unavailable): treat the link as metered so a background check never spends data by mistake.
        let Ok(nlm) = CoCreateInstance::<_, INetworkListManager>(&NetworkListManager, None, CLSCTX_ALL) else {
            return true;
        };
        let Ok(conns) = nlm.GetNetworkConnections() else {
            return true;
        };
        let mut buf = [None; 1];
        while conns.Next(&mut buf, None).is_ok() {
            let Some(c) = buf[0].take() else {
                break;
            };
            if !c.IsConnectedToInternet().is_ok_and(|b| b.as_bool()) {
                continue;
            }
            if let Ok(cost) = c.cast::<INetworkConnectionCost>().and_then(|cc| cc.GetCost())
                && cost_is_metered(cost)
            {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_metered_cost_flags_count() {
        assert!(!cost_is_metered(0));
        assert!(!cost_is_metered(1)); // unrestricted
        for flag in [2, 4, 0x10000, 0x20000, 0x40000, 0x80000] {
            assert!(cost_is_metered(flag));
            assert!(cost_is_metered(1 | flag));
        }
    }
}
