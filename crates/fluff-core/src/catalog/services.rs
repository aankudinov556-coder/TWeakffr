use super::*;
use crate::model::Category::Services as S;
use StartType::{Automatic, Disabled, Manual};

pub(super) fn tweaks() -> Vec<Tweak> {
    vec![
        tw(S, "fax", Risk::Safe).rec().svc("Fax", Disabled, Manual).done(),
        tw(S, "retail_demo", Risk::Safe)
            .rec()
            .svc("RetailDemo", Disabled, Manual)
            .done(),
        tw(S, "maps", Risk::Safe)
            .rec()
            .svc("MapsBroker", Disabled, Automatic)
            .done(),
        tw(S, "wallet", Risk::Safe)
            .svc("WalletService", Disabled, Manual)
            .done(),
        tw(S, "parental_controls", Risk::Safe)
            .svc("WpcMonSvc", Disabled, Manual)
            .done(),
        tw(S, "wmp_network", Risk::Safe)
            .rec()
            .svc("WMPNetworkSvc", Disabled, Manual)
            .done(),
        tw(S, "diag_hub", Risk::Safe)
            .svc("diagnosticshub.standardcollector.service", Disabled, Manual)
            .done(),
        tw(S, "print_spooler", Risk::Moderate)
            .svc("Spooler", Disabled, Automatic)
            .done(),
        tw(S, "xbox", Risk::Moderate)
            .svc("XblAuthManager", Disabled, Manual)
            .svc("XblGameSave", Disabled, Manual)
            .svc("XboxNetApiSvc", Disabled, Manual)
            .done(),
        tw(S, "phone", Risk::Moderate).svc("PhoneSvc", Disabled, Manual).done(),
        tw(S, "geolocation", Risk::Moderate)
            .svc("lfsvc", Disabled, Manual)
            .done(),
    ]
}
