use {
    criterion::{
        BenchmarkId, Criterion, SamplingMode, Throughput, black_box, criterion_group,
        criterion_main,
    },
    payments_engine::{
        domain::{amount::Amount, command::Command, engine::Engine},
        input::csv::Record,
        output::csv::write_accounts,
    },
    rust_decimal::Decimal,
    std::{fmt::Write as _, time::Duration},
};

const SIZES: [usize; 3] = [1_000, 10_000, 100_000];
const CYCLE_LEN: usize = 10;
const REUSABLE_CLIENT_ONE: u16 = 1;
const REUSABLE_CLIENT_TWO: u16 = 2;
const REUSABLE_CLIENT_THREE: u16 = 3;
const FIRST_CHARGEBACK_CLIENT: u16 = 4;
const CHARGEBACK_CLIENT_POOL_SIZE: usize = (u16::MAX as usize) - 3;
const MAX_FULLY_VALID_SIZE: usize = CHARGEBACK_CLIENT_POOL_SIZE * CYCLE_LEN;

struct MixedWorkload {
    commands: Vec<Command>,
    csv: Vec<u8>,
}

fn amount(value: Decimal) -> Amount {
    Amount::try_from(value).unwrap()
}

fn chargeback_client_for_cycle(cycle: usize) -> u16 {
    FIRST_CHARGEBACK_CLIENT + (cycle % CHARGEBACK_CLIENT_POOL_SIZE) as u16
}

fn push_deposit(commands: &mut Vec<Command>, csv: &mut String, client_id: u16, tx_id: u32) {
    commands.push(Command::Deposit {
        client_id,
        tx_id,
        amount: amount(Decimal::TWO),
    });
    writeln!(csv, "deposit,{client_id},{tx_id},2.0").unwrap();
}

fn push_withdrawal(commands: &mut Vec<Command>, csv: &mut String, client_id: u16, tx_id: u32) {
    commands.push(Command::Withdrawal {
        client_id,
        tx_id,
        amount: amount(Decimal::ONE),
    });
    writeln!(csv, "withdrawal,{client_id},{tx_id},1.0").unwrap();
}

fn push_dispute(commands: &mut Vec<Command>, csv: &mut String, client_id: u16, tx_id: u32) {
    commands.push(Command::Dispute { client_id, tx_id });
    writeln!(csv, "dispute,{client_id},{tx_id},").unwrap();
}

fn push_resolve(commands: &mut Vec<Command>, csv: &mut String, client_id: u16, tx_id: u32) {
    commands.push(Command::Resolve { client_id, tx_id });
    writeln!(csv, "resolve,{client_id},{tx_id},").unwrap();
}

fn push_chargeback(commands: &mut Vec<Command>, csv: &mut String, client_id: u16, tx_id: u32) {
    commands.push(Command::Chargeback { client_id, tx_id });
    writeln!(csv, "chargeback,{client_id},{tx_id},").unwrap();
}

fn build_mixed_workload(size: usize) -> MixedWorkload {
    let mut commands = Vec::with_capacity(size);
    let mut csv = String::with_capacity(size.saturating_mul(24) + 24);
    let mut next_tx_id = 1_u32;

    csv.push_str("type,client,tx,amount\n");

    for cycle in 0..size.div_ceil(CYCLE_LEN) {
        let chargeback_client = chargeback_client_for_cycle(cycle);

        let deposit_one_tx = next_tx_id;
        next_tx_id += 1;
        let deposit_two_tx = next_tx_id;
        next_tx_id += 1;
        let deposit_three_tx = next_tx_id;
        next_tx_id += 1;
        let chargeback_deposit_tx = next_tx_id;
        next_tx_id += 1;
        let withdrawal_one_tx = next_tx_id;
        next_tx_id += 1;
        let withdrawal_two_tx = next_tx_id;
        next_tx_id += 1;

        let remaining = size - commands.len();
        let cycle_len = remaining.min(CYCLE_LEN);

        for index_in_cycle in 0..cycle_len {
            match index_in_cycle {
                0 => push_deposit(&mut commands, &mut csv, REUSABLE_CLIENT_ONE, deposit_one_tx),
                1 => push_deposit(&mut commands, &mut csv, REUSABLE_CLIENT_TWO, deposit_two_tx),
                2 => push_deposit(
                    &mut commands,
                    &mut csv,
                    REUSABLE_CLIENT_THREE,
                    deposit_three_tx,
                ),
                3 => push_deposit(
                    &mut commands,
                    &mut csv,
                    chargeback_client,
                    chargeback_deposit_tx,
                ),
                4 => push_withdrawal(
                    &mut commands,
                    &mut csv,
                    REUSABLE_CLIENT_ONE,
                    withdrawal_one_tx,
                ),
                5 => push_withdrawal(
                    &mut commands,
                    &mut csv,
                    REUSABLE_CLIENT_TWO,
                    withdrawal_two_tx,
                ),
                6 => push_dispute(
                    &mut commands,
                    &mut csv,
                    REUSABLE_CLIENT_THREE,
                    deposit_three_tx,
                ),
                7 => push_dispute(
                    &mut commands,
                    &mut csv,
                    chargeback_client,
                    chargeback_deposit_tx,
                ),
                8 => push_resolve(
                    &mut commands,
                    &mut csv,
                    REUSABLE_CLIENT_THREE,
                    deposit_three_tx,
                ),
                9 => push_chargeback(
                    &mut commands,
                    &mut csv,
                    chargeback_client,
                    chargeback_deposit_tx,
                ),
                _ => unreachable!(),
            }
        }

        if commands.len() == size {
            break;
        }
    }

    MixedWorkload {
        commands,
        csv: csv.into_bytes(),
    }
}

fn run_engine(commands: &[Command]) {
    let mut engine = Engine::default();

    for command in commands.iter().cloned() {
        let _ = engine.apply(black_box(command));
    }

    black_box(engine);
}

fn run_pipeline(input: &[u8]) {
    let mut engine = Engine::default();

    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_reader(input);

    for result in reader.deserialize() {
        let record: Record = match result {
            Ok(record) => record,
            Err(_) => continue,
        };

        let command = match Command::try_from(record) {
            Ok(command) => command,
            Err(_) => continue,
        };

        let _ = engine.apply(command);
    }

    let mut output = Vec::new();
    write_accounts(&mut output, &engine).unwrap();
    black_box(output);
}

fn benchmark_matrix(c: &mut Criterion) {
    for &size in &SIZES {
        debug_assert!(size <= MAX_FULLY_VALID_SIZE || size == 1_000_000);
    }

    let mut engine_group = c.benchmark_group("engine_mixed");
    engine_group.sampling_mode(SamplingMode::Flat);
    engine_group.sample_size(10);
    engine_group.warm_up_time(Duration::from_secs(1));
    engine_group.measurement_time(Duration::from_secs(8));

    for &size in &SIZES {
        let workload = build_mixed_workload(size);
        engine_group.throughput(Throughput::Elements(size as u64));
        engine_group.bench_with_input(
            BenchmarkId::from_parameter(size),
            &workload.commands,
            |b, commands| {
                b.iter(|| run_engine(commands));
            },
        );
    }

    engine_group.finish();

    let mut pipeline_group = c.benchmark_group("pipeline_mixed");
    pipeline_group.sampling_mode(SamplingMode::Flat);
    pipeline_group.sample_size(10);
    pipeline_group.warm_up_time(Duration::from_secs(1));
    pipeline_group.measurement_time(Duration::from_secs(8));

    for &size in &SIZES {
        let workload = build_mixed_workload(size);
        pipeline_group.throughput(Throughput::Elements(size as u64));
        pipeline_group.bench_with_input(
            BenchmarkId::from_parameter(size),
            &workload.csv,
            |b, input| {
                b.iter(|| run_pipeline(black_box(input.as_slice())));
            },
        );
    }

    pipeline_group.finish();
}

criterion_group! {
    name = benches;
    config = Criterion::default().configure_from_args();
    targets = benchmark_matrix
}
criterion_main!(benches);
