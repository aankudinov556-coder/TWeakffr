use super::*;
use crate::model::Category::Updates as U;

pub(super) fn tweaks() -> Vec<Tweak> {
    let wu = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate";
    let au = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU";
    vec![
        tw(U, "no_auto_restart", Risk::Safe)
            .rec()
            .dw(LM, au, "NoAutoRebootWithLoggedOnUsers", 1, None)
            .done(),
        tw(U, "no_driver_updates", Risk::Moderate)
            .dw(LM, wu, "ExcludeWUDriversInQualityUpdate", 1, None)
            .done(),
        tw(U, "defer_feature", Risk::Moderate)
            .dw(LM, wu, "DeferFeatureUpdates", 1, None)
            .dw(LM, wu, "DeferFeatureUpdatesPeriodInDays", 365, None)
            .done(),
        tw(U, "defer_quality", Risk::Moderate)
            .dw(LM, wu, "DeferQualityUpdates", 1, None)
            .dw(LM, wu, "DeferQualityUpdatesPeriodInDays", 7, None)
            .done(),
        tw(U, "store_auto_update_off", Risk::Moderate)
            .dw(LM, r"SOFTWARE\Policies\Microsoft\WindowsStore", "AutoDownload", 2, None)
            .done(),
        tw(U, "no_mrt", Risk::Moderate)
            .dw(LM, r"SOFTWARE\Policies\Microsoft\MRT", "DontOfferThroughWUAU", 1, None)
            .done(),
        tw(U, "no_auto_update", Risk::Dangerous)
            .dw(LM, au, "NoAutoUpdate", 1, None)
            .done(),
        tw(U, "services_off", Risk::Dangerous)
            .svc("wuauserv", StartType::Disabled, StartType::Manual)
            .svc("UsoSvc", StartType::Disabled, StartType::Automatic)
            .reboot()
            .done(),
    ]
}
