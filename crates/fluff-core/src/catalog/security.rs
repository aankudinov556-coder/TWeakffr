use super::*;
use crate::model::Category::Security as X;

pub(super) fn tweaks() -> Vec<Tweak> {
    let device_guard = r"SYSTEM\CurrentControlSet\Control\DeviceGuard";
    let uac = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System";
    vec![
        tw(X, "vbs_off", Risk::Dangerous)
            .dw(LM, device_guard, "EnableVirtualizationBasedSecurity", 0, None)
            .dw(
                LM,
                &format!(r"{device_guard}\Scenarios\HypervisorEnforcedCodeIntegrity"),
                "Enabled",
                0,
                None,
            )
            .reboot()
            .done(),
        tw(X, "mitigations_off", Risk::Dangerous)
            .dw(LM, MEMORY_MANAGEMENT, "FeatureSettingsOverride", 3, None)
            .dw(LM, MEMORY_MANAGEMENT, "FeatureSettingsOverrideMask", 3, None)
            .reboot()
            .done(),
        tw(X, "defender_realtime_off", Risk::Dangerous)
            .shell(
                vec![Cmd::powershell("Set-MpPreference -DisableRealtimeMonitoring $true")],
                vec![Cmd::powershell("Set-MpPreference -DisableRealtimeMonitoring $false")],
                Probe::OutputEquals {
                    cmd: Cmd::powershell("(Get-MpPreference).DisableRealtimeMonitoring"),
                    expect: "True".into(),
                },
            )
            .done(),
        tw(X, "smartscreen_off", Risk::Dangerous)
            .dw(
                LM,
                r"SOFTWARE\Policies\Microsoft\Windows\System",
                "EnableSmartScreen",
                0,
                None,
            )
            .dw(
                CU,
                r"Software\Microsoft\Windows\CurrentVersion\AppHost",
                "EnableWebContentEvaluation",
                0,
                None,
            )
            .done(),
        tw(X, "uac_silent", Risk::Dangerous)
            .dw(LM, uac, "ConsentPromptBehaviorAdmin", 0, Some(5))
            .dw(LM, uac, "PromptOnSecureDesktop", 0, Some(1))
            .done(),
    ]
}
