use ont_simulator::{DEFAULT_SERIAL, FaultMode, Result, Simulator, model};
use std::time::{Duration, Instant};

fn run() -> Result<()> {
    let mut host = "127.0.0.1".to_string();
    let mut port = 8080_u16;
    let mut interval = 5_u64;
    let mut serial = DEFAULT_SERIAL.to_string();
    let mut iterations: Option<u64> = None;
    let mut seed = 42_u64;
    let mut timeout = 10_u64;
    let mut fault = FaultMode::None;
    let mut tls = false;
    let mut insecure = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--help" || arg == "-h" {
            println!(
                "ont-simulator [-host HOST] [-port PORT] [-serial OUI-CLASS-SN] [-interval SECONDS] [--iterations N] [--seed N] [--timeout SECONDS] [--fault none|truncated|no-serial|garbage|fault9005] [--tls] [--insecure]"
            );
            return Ok(());
        }
        if arg == "--tls" {
            tls = true;
            continue;
        }
        if arg == "--insecure" {
            insecure = true;
            continue;
        }
        let value = args
            .next()
            .ok_or_else(|| format!("missing value for {arg}"))?;
        match arg.as_str() {
            "-host" | "--host" => host = value,
            "-port" | "--port" => port = value.parse()?,
            "-serial" | "--serial" => serial = value,
            "-interval" | "--interval" => interval = value.parse()?,
            "--iterations" => iterations = Some(value.parse()?),
            "--seed" => seed = value.parse()?,
            "--timeout" => timeout = value.parse()?,
            "--fault" => fault = FaultMode::parse(&value)?,
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    if interval == 0 || iterations == Some(0) {
        return Err("interval and iteration count must be positive".into());
    }
    let mut sim = Simulator::new(&host, port, &serial, seed, Duration::from_secs(timeout))?;
    sim.fault = fault;
    if tls {
        sim = sim.with_tls(insecure)?;
    }
    println!(
        "ONT simulator Rust {serial} -> {host}:{port}, libtrModern {} codec {}, model {} params",
        model::version(),
        model::codec_version(),
        model::PARAM_COUNT
    );
    println!("Model values sent: {} params", sim.publish_model()?);
    let start = Instant::now();
    let mut done = 0u64;
    loop {
        let t = sim.cycle(start.elapsed().as_secs())?;
        println!("InformResponse validated; telemetry {t}");
        done += 1;
        if iterations.is_some_and(|n| done >= n) {
            break;
        }
        std::thread::sleep(Duration::from_secs(interval));
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ont-simulator: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
