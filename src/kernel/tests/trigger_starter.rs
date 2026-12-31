use kernel::{
    Every, Initiation, OnDataChange, Phase, Sublayer, Transmission, TriggerError,
};

#[test]
fn every_allows_pull_in_and_push_out() {
    let pull = Every {
        service_id: "contacts_pull_in".into(),
        transmission: Transmission::Inbound,
        initiation: Initiation::Pull,
    };
    pull.ensure_self_starter().unwrap();
    let push = Every {
        service_id: "contacts_push_out".into(),
        transmission: Transmission::Outbound,
        initiation: Initiation::Push,
    };
    push.ensure_self_starter().unwrap();
}

#[test]
fn every_rejects_push_in() {
    let trig = Every {
        service_id: "webhook".into(),
        transmission: Transmission::Inbound,
        initiation: Initiation::Push,
    };
    let err = trig.ensure_self_starter().unwrap_err();
    assert!(matches!(err, TriggerError { .. }));
    let integrated: kernel::IntegrationError = err.into();
    assert_eq!(integrated.failure.sublayer, Sublayer::Interaction);
    assert_eq!(integrated.failure.phase, Phase::Discovery);
}

#[test]
fn on_data_change_matches_every_starter_rules() {
    let ok = OnDataChange {
        service_id: "sync".into(),
        transmission: Transmission::Inbound,
        initiation: Initiation::Pull,
    };
    ok.ensure_self_starter().unwrap();
    let bad = OnDataChange {
        service_id: "serve".into(),
        transmission: Transmission::Outbound,
        initiation: Initiation::Pull,
    };
    bad.ensure_self_starter().unwrap_err();
}