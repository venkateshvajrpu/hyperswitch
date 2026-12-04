//! Runnable demonstration of cost-aware routing.
//!
//! Prints the chosen connector and the full JSON decision trace for three scenarios, so the custom
//! logic is visible in a decision trace without needing the whole Hyperswitch monolith recompiled.
//!
//! Run with: `cargo run --bin trace_demo`

use cost_aware_routing::{
    decide, ConnectorCost, ConnectorHealth, PaymentContext, RoutingConfig,
};

fn config() -> RoutingConfig {
    // Cost table + floor are configuration, not code — add a connector or reprice here, no logic change.
    RoutingConfig {
        min_success_rate: 0.85,
        costs: vec![
            ConnectorCost { connector: "stripe".into(), percent_bps: 290, flat_fee_minor: 30 },
            ConnectorCost { connector: "adyen".into(), percent_bps: 260, flat_fee_minor: 11 },
            ConnectorCost { connector: "razorpay".into(), percent_bps: 200, flat_fee_minor: 0 },
        ],
    }
}

fn health(name: &str, sr: f64, currencies: &[&str]) -> ConnectorHealth {
    ConnectorHealth {
        connector: name.into(),
        success_rate: sr,
        supported_currencies: currencies.iter().map(|s| s.to_string()).collect(),
    }
}

fn run(title: &str, payment: PaymentContext, health: Vec<ConnectorHealth>) {
    let decision = decide(&payment, &health, &config());
    println!("\n=== {title} ===");
    println!(
        "payment: bin={} currency={} amount_minor={}",
        payment.bin, payment.currency, payment.amount_minor
    );
    println!("chosen : {:?}", decision.chosen);
    println!(
        "trace  : {}",
        serde_json::to_string_pretty(&decision.trace).expect("trace serializes")
    );
}

fn main() {
    // 1. Happy path: both connectors clear the floor -> cheapest (adyen) wins.
    run(
        "Scenario 1 — cheapest-above-floor",
        PaymentContext { bin: "411111".into(), currency: "USD".into(), amount_minor: 5000 },
        vec![health("stripe", 0.91, &["USD"]), health("adyen", 0.88, &["USD"])],
    );

    // 2. Edge: the cheapest connector is below the floor -> excluded despite lower cost.
    run(
        "Scenario 2 — cheap-but-unreliable excluded",
        PaymentContext { bin: "411111".into(), currency: "USD".into(), amount_minor: 5000 },
        vec![health("adyen", 0.70, &["USD"]), health("stripe", 0.92, &["USD"])],
    );

    // 3. Failure mode: nobody clears the floor -> graceful fallback to the most reliable.
    run(
        "Scenario 3 — graceful fallback (none clear floor)",
        PaymentContext { bin: "508227".into(), currency: "USD".into(), amount_minor: 5000 },
        vec![health("stripe", 0.80, &["USD"]), health("adyen", 0.83, &["USD"])],
    );
}
