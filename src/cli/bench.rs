use std::sync::Arc;

use anyhow::Result;

use crate::{
    executor::agent::AgentClient,
    models::control::{Benchmark, ControlForm, ControlFormTicket},
};

use super::{format_bandwidth, format_bytes, poll_ticket, KB, MB};

/// Send and poll a batch of Benchmark tickets for one direction.
///
/// `outbound = true`  → measures OUT throughput (client → agent, `outbound_size` set).
/// `outbound = false` → measures IN  throughput (agent → client, `inbound_size` set).
///
/// Uses the shared [`poll_ticket`] helper so the final serviced `Benchmark` form
/// (and any ticket-level or form-level error) is available for completion checks.
async fn bench_run_direction(
    client: Arc<AgentClient>,
    agtuuid: String,
    size: usize,
    concurrency: usize,
    timeout_secs: u64,
    outbound: bool,
) -> Vec<ControlFormTicket> {
    let tickets: Vec<ControlFormTicket> = (0..concurrency)
        .map(|_| {
            let form = if outbound {
                ControlForm::Benchmark(Benchmark {
                    outbound_size: Some(size as i64),
                    inbound_size: None,
                    ..Default::default()
                })
            } else {
                ControlForm::Benchmark(Benchmark {
                    outbound_size: None,
                    inbound_size: Some(size as i64),
                    ..Default::default()
                })
            };
            ControlFormTicket {
                dst: agtuuid.clone(),
                form,
                ..ControlFormTicket::default()
            }
        })
        .collect();

    let mut join_set = tokio::task::JoinSet::new();
    for ticket in tickets {
        let c = Arc::clone(&client);
        join_set.spawn(async move { c.send_ticket(ticket).await });
    }
    let mut sent: Vec<ControlFormTicket> = Vec::new();
    while let Some(res) = join_set.join_next().await {
        match res {
            Ok(Ok(t)) => sent.push(t),
            Ok(Err(e)) => eprintln!("bench send error: {e}"),
            Err(e) => eprintln!("join error: {e}"),
        }
    }

    let mut join_set = tokio::task::JoinSet::new();
    for ticket in sent {
        let c = Arc::clone(&client);
        join_set.spawn(async move { poll_ticket(c, ticket, timeout_secs).await });
    }
    let mut polled: Vec<ControlFormTicket> = Vec::new();
    while let Some(res) = join_set.join_next().await {
        match res {
            Ok(t) => polled.push(t),
            Err(e) => eprintln!("join error: {e}"),
        }
    }
    polled
}

async fn bench_run(
    client: Arc<AgentClient>,
    agtuuid: String,
    size: usize,
    concurrency: usize,
    timeout_secs: u64,
) {
    let out_tickets = bench_run_direction(
        Arc::clone(&client),
        agtuuid.clone(),
        size,
        concurrency,
        timeout_secs,
        true,
    )
    .await;
    let in_tickets = bench_run_direction(
        Arc::clone(&client),
        agtuuid,
        size,
        concurrency,
        timeout_secs,
        false,
    )
    .await;

    // A ticket only counts as completed if it was actually serviced (service_time
    // set) with neither a ticket-level error (e.g. rejected for exceeding a max
    // message size before being serviced) nor a form-level error (e.g. the
    // destination agent serviced the ticket but the control form processing
    // itself failed).
    let calculate = |tickets: &[ControlFormTicket]| {
        let completed: Vec<&ControlFormTicket> = tickets
            .iter()
            .filter(|t| {
                let form_error = matches!(&t.form, ControlForm::Benchmark(f) if f.error.is_some());
                t.service_time.is_some() && t.error.is_none() && !form_error
            })
            .collect();
        let elapsed = completed
            .iter()
            .filter_map(|t| t.service_time.map(|s| s - t.create_time))
            .fold(0.0f64, f64::max);
        let ok = completed.len();
        let bw = if elapsed > 0.0 {
            (ok * size) as f64 / elapsed
        } else {
            0.0
        };
        (elapsed, ok, bw)
    };
    let (out_elapsed, out_ok, out_bw) = calculate(&out_tickets);
    let (in_elapsed, in_ok, in_bw) = calculate(&in_tickets);
    let elapsed_col = format!("{out_elapsed:.3}s / {in_elapsed:.3}s");
    let ok_col = format!("{out_ok}:{concurrency} / {in_ok}:{concurrency}");
    let bandwidth_col = format!("{} / {}", format_bandwidth(out_bw), format_bandwidth(in_bw));
    println!(
        "   {:<23} {:<12} {:<17} {:<10} {}",
        elapsed_col,
        format_bytes(((out_ok + in_ok) * size) as f64),
        ok_col,
        format_bytes(size as f64),
        bandwidth_col,
    );
}

pub async fn cmd_bench(client: Arc<AgentClient>, agtuuid: String, timeout: u64) -> Result<()> {
    println!();
    println!("{}", "=".repeat(76));
    println!("Benchmark Results for {agtuuid}");
    println!("{}", "=".repeat(76));
    println!();

    println!(
        "   {:.<23} {:.<12} {:.<17} {:.<10} Bandwidth (out/in)",
        "Elapsed (out/in)", "Total Bytes", "Success (out/in)", "Bytes/Op"
    );
    println!("{}", "-".repeat(76));

    let sizes: Vec<usize> = (0..21).map(|x| KB << x).collect();
    let concurrencies: Vec<usize> = (0..5).map(|x| 1 << x).collect();

    for size in &sizes {
        for concurrency in &concurrencies {
            if size * concurrency > 256 * MB {
                continue;
            }
            bench_run(
                Arc::clone(&client),
                agtuuid.clone(),
                *size,
                *concurrency,
                timeout,
            )
            .await;
        }
    }

    println!("{}", "-".repeat(76));
    println!();
    println!("{}", "=".repeat(76));
    println!();
    Ok(())
}
