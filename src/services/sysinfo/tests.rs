use super::disk::read_disk_command;
use super::*;

fn sample() -> Reading {
    Reading {
        cpu: parse_cpu_times("cpu  100 0 100 800 0 0 0 0 0 0"),
        mem: Some((12288000, 16384000)),
        disk: Some((200, 50)),
        temp_c: Some(48.5),
    }
}

#[test]
fn cpu_percent_from_two_samples() {
    let a = parse_cpu_times("cpu  100 0 100 800 0 0 0 0 0 0").unwrap();
    let b = parse_cpu_times("cpu  200 0 200 1400 0 0 0 0 0 0").unwrap();
    // 200 busy / 800 total delta
    assert!((cpu_percent(a, b) - 25.0).abs() < 0.5);
}

#[test]
fn cpu_times_split_busy_and_idle() {
    let times = parse_cpu_times("cpu 10 1 20 300 40 5 6 7 8 9").unwrap();
    assert_eq!(times.busy, 49);
    assert_eq!(times.idle, 340);
    assert_eq!(
        parse_cpu_times("cpu 1 2 3 4").map(|t| t.busy),
        Some(6),
        "missing counters count as zero"
    );
}

#[test]
fn cpu_parser_rejects_non_cpu_lines_and_zero_deltas() {
    assert!(parse_cpu_times("intr 1 2 3").is_none());
    assert!(parse_cpu_times("").is_none());
    let a = parse_cpu_times("cpu 1 0 0 1").unwrap();
    assert_eq!(cpu_percent(a, a), 0.0);
}

#[test]
fn cpu_percent_never_underflows_a_reset_counter() {
    let prev = parse_cpu_times("cpu 200 0 200 1400 0 0 0 0 0 0").unwrap();
    let cur = parse_cpu_times("cpu 100 0 100 800 0 0 0 0 0 0").unwrap();
    assert_eq!(cpu_percent(prev, cur), 0.0);
}

#[test]
fn meminfo_reports_used_and_total_kib() {
    let s = "MemTotal: 16384000 kB\nMemAvailable: 4096000 kB\n";
    assert_eq!(parse_meminfo(s), Some((12288000, 16384000)));
    assert_eq!(parse_meminfo("MemTotal: 100 kB\n"), None);
    assert_eq!(parse_meminfo(""), None);
}

#[test]
fn temp_reads_millidegrees() {
    assert_eq!(parse_temp_millideg("48500\n"), Some(48.5));
    assert_eq!(parse_temp_millideg("-5000\n"), Some(-5.0));
    assert_eq!(parse_temp_millideg("garbage"), None);
    assert_eq!(parse_temp_millideg("inf"), None);
    assert_eq!(parse_temp_millideg("NaN"), None);
}

#[test]
fn df_reports_total_and_used_bytes() {
    let out =
        "Filesystem 1-blocks Used Available Capacity Mounted on\n/dev/sda1 1000 250 750 25% /\n";
    assert_eq!(parse_df(out), Some((1000, 250)));
    assert_eq!(parse_df("Filesystem 1-blocks\n"), None);
    assert_eq!(
        parse_df("Filesystem 1-blocks Used\n/dev/sda1 x 250 750 25% /\n"),
        None
    );
}

#[tokio::test]
async fn df_non_zero_exit_is_unavailable() {
    let (disk, warned) = read_disk_command("false", false).await;
    assert_eq!(disk, None);
    assert!(warned);
}

#[test]
fn snapshot_turns_deltas_and_fractions_into_a_reading() {
    let prev = parse_cpu_times("cpu 0 0 0 0").unwrap();
    let snap = sample().snapshot(Some(prev)).unwrap();
    assert!((snap.cpu - 20.0).abs() < 0.5); // 200 busy / 1000 total
    assert_eq!((snap.mem_used, snap.mem_total), (12288000, 16384000));
    assert!((snap.disk_used - 0.25).abs() < 0.001);
    assert_eq!(snap.disk_total, 200);
    assert_eq!(snap.temp_c, Some(48.5));
}

#[test]
fn disk_fraction_guards_zero_total() {
    let mut reading = sample();
    reading.disk = Some((0, 0));
    let snap = reading.snapshot(None).unwrap();
    assert_eq!(snap.disk_used, 0.0);
    assert_eq!(snap.disk_total, 0);
}

#[test]
fn missing_cpu_or_memory_makes_the_snapshot_unavailable() {
    let mut reading = sample();
    reading.cpu = None;
    assert!(reading.snapshot(None).is_none());
    let mut reading = sample();
    reading.mem = None;
    assert!(reading.snapshot(None).is_none());
}

#[test]
fn refresh_keeps_the_last_good_cpu_and_memory() {
    let prev = parse_cpu_times("cpu 0 0 0 0").unwrap();
    let last = sample().snapshot(Some(prev)).unwrap();
    let reading = Reading {
        cpu: None,
        mem: None,
        disk: Some((400, 100)),
        temp_c: Some(50.0),
    };
    let refreshed = reading.refresh(&last);
    assert_eq!(refreshed.cpu, last.cpu);
    assert_eq!(
        (refreshed.mem_used, refreshed.mem_total),
        (last.mem_used, last.mem_total)
    );
    assert!((refreshed.disk_used - 0.25).abs() < 0.001);
    assert_eq!(refreshed.disk_total, 400);
    assert_eq!(refreshed.temp_c, Some(50.0));

    let empty = Reading {
        cpu: None,
        mem: None,
        disk: None,
        temp_c: None,
    };
    assert_eq!(empty.refresh(&last), last);
}

#[test]
fn read_parses_injected_proc_and_thermal_roots() {
    let dir = tempfile::tempdir().unwrap();
    let proc = dir.path().join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    std::fs::write(proc.join("stat"), "cpu  200 0 200 1400 0 0 0 0 0 0\n").unwrap();
    std::fs::write(
        proc.join("meminfo"),
        "MemTotal: 16384000 kB\nMemAvailable: 4096000 kB\n",
    )
    .unwrap();
    let thermal = dir.path().join("thermal");
    std::fs::create_dir_all(thermal.join("thermal_zone0")).unwrap();
    std::fs::write(thermal.join("thermal_zone0/temp"), "48500\n").unwrap();

    let reading = read(&proc, &thermal, Some((1000, 250)));
    assert_eq!(reading.mem, Some((12288000, 16384000)));
    assert_eq!(reading.temp_c, Some(48.5));
    assert_eq!(reading.disk, Some((1000, 250)));
    assert_eq!(reading.snapshot(None).map(|snap| snap.cpu), Some(0.0));
}

#[test]
fn read_with_empty_roots_is_all_none() {
    let dir = tempfile::tempdir().unwrap();
    let reading = read(dir.path(), dir.path(), None);
    assert!(reading.cpu.is_none());
    assert!(reading.mem.is_none());
    assert!(reading.temp_c.is_none());
    assert!(reading.snapshot(None).is_none());
}

#[test]
fn read_temp_skips_unreadable_zones() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("thermal_zone0")).unwrap();
    std::fs::create_dir_all(dir.path().join("thermal_zone1")).unwrap();
    std::fs::write(dir.path().join("thermal_zone1/temp"), "41000\n").unwrap();
    assert_eq!(read_temp(dir.path()), Some(41.0));
    assert_eq!(read_temp(&dir.path().join("absent")), None);
}
