//! æ jaula: código de agente en jillclimb, con tope de combustible y sin E/S.
#![forbid(unsafe_code)]
#![cfg(test)]

use jillclimb::{CompileOptions, Limit, Policy, Realm, Resource, Value, compile};
use jillclimb_host::{Local, run};
use jillclimb_snapshot_examples::{Encoding, Output};

const PLAN: f64 = 103.0;

/// El plan del agente corre sin red ni sistema y el snapshot guarda el
/// combustible gastado; el host escribe los bytes para sellarlos como recibo.
#[test]
fn plan_del_agente_y_recibo() {
    let mut policy = Policy::default();
    policy.set(Resource::Fuel, Limit::Finite(1_000_000));
    let program = run(compile(&Local, include_str!("cases/agente.js"), CompileOptions::default(), &policy)).unwrap();
    let realm = Realm::new(&Local, &policy);
    let out = run(realm.execute(&program)).unwrap();
    assert_eq!(out, Value::Number(PLAN));
    let mut output = Output::new(Encoding::Fixed);
    let checkpoint = realm.snapshot(&mut output).unwrap();
    let spent = checkpoint.budget().used(Resource::Fuel);
    assert!(spent > 0);
    if let Ok(dir) = std::env::var("TEST_UNDECLARED_OUTPUTS_DIR") {
        std::fs::write(format!("{dir}/snapshot.bin"), output.bytes()).unwrap();
        std::fs::write(format!("{dir}/fuel.txt"), format!("{spent}\n")).unwrap();
    }
}

/// Un bucle infinito no cuelga al host: se pausa al agotar el combustible y
/// el host decide si le da más.
#[test]
fn bucle_infinito_se_pausa() {
    let mut policy = Policy::default();
    policy.set(Resource::Fuel, Limit::Finite(50_000));
    let program = run(compile(&Local, include_str!("cases/bucle.js"), CompileOptions::default(), &policy)).unwrap();
    let realm = Realm::new(&Local, &policy);
    let mut task = std::pin::pin!(realm.execute(&program));
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    for _ in 0..3 {
        assert!(task.as_mut().poll(&mut cx).is_pending());
    }
}
