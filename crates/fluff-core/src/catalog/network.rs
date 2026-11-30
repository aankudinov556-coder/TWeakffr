use super::*;
use crate::model::Category::Network as N;

pub(super) fn tweaks() -> Vec<Tweak> {
    let ifaces = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";
    vec![
        tw(N, "throttling_off", Risk::Safe)
            .rec()
            .dw(LM, SYSTEM_PROFILE, "NetworkThrottlingIndex", 0xFFFF_FFFF, Some(10))
            .reboot()
            .done(),
        tw(N, "nagle_off", Risk::Moderate)
            .each_subkey_dw(LM, ifaces, "TcpAckFrequency", 1, None)
            .each_subkey_dw(LM, ifaces, "TCPNoDelay", 1, None)
            .reboot()
            .done(),
        tw(N, "delivery_p2p_off", Risk::Safe)
            .rec()
            .dw(
                LM,
                r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization",
                "DODownloadMode",
                0,
                None,
            )
            .done(),
        tw(N, "ndu_off", Risk::Moderate)
            .svc("Ndu", StartType::Disabled, StartType::Automatic)
            .reboot()
            .done(),
        tw(N, "llmnr_off", Risk::Safe)
            .dw(
                LM,
                r"SOFTWARE\Policies\Microsoft\Windows NT\DNSClient",
                "EnableMulticast",
                0,
                None,
            )
            .done(),
        tw(N, "auto_doh", Risk::Safe)
            .dw(
                LM,
                r"SYSTEM\CurrentControlSet\Services\Dnscache\Parameters",
                "EnableAutoDoh",
                2,
                None,
            )
            .reboot()
            .done(),
    ]
}
