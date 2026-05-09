/// DARWINIAN CLEANER v0.1.0
/// A self-evolving system optimizer. Survival of the fastest.
use colored::*;
use rand::Rng;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use sysinfo::{PidExt, ProcessExt, System, SystemExt};
use walkdir::WalkDir;

#[derive(Debug, Clone)]
struct Dna {
    generation: u32,
    aggression: f64,
    min_age_days: u64,
    bloat_extensions: Vec<String>,
    fitness: f64,
}

impl Dna {
    fn genesis() -> Self {
        Dna {
            generation: 1,
            aggression: 0.3,
            min_age_days: 7,
            bloat_extensions: vec![
                "tmp".into(), "log".into(), "bak".into(),
                "pyc".into(), "pyo".into(), "class".into(),
                "o".into(), "obj".into(), "swp".into(), "swo".into(),
            ],
            fitness: 0.0,
        }
    }

    fn evolve(&self, bytes_freed: u64, time_ms: u128) -> Self {
        let mut rng = rand::thread_rng();
        let mut child = self.clone();
        child.generation += 1;

        child.fitness = if time_ms > 0 {
            bytes_freed as f64 / time_ms as f64
        } else {
            0.0
        };

        // Adapt aggression based on fitness
        if child.fitness > 50.0 {
            child.aggression = (child.aggression + rng.gen_range(0.05..0.15)).min(1.0);
            child.min_age_days = child.min_age_days.saturating_sub(1).max(1);
        } else {
            child.aggression = (child.aggression - rng.gen_range(0.0..0.05)).max(0.1);
            child.min_age_days += 1;
        }

        // Mutate extension list
        let pool = ["dmp","crash","err","old","orig","temp","rej","ncb","suo","aps"];
        if rng.gen_bool(0.5) {
            let pick = pool[rng.gen_range(0..pool.len())].to_string();
            if !child.bloat_extensions.contains(&pick) {
                child.bloat_extensions.push(pick);
            }
        }
        if rng.gen_bool(0.2) && child.bloat_extensions.len() > 5 {
            let drop = rng.gen_range(0..child.bloat_extensions.len());
            child.bloat_extensions.remove(drop);
        }

        child
    }
}

struct Victim {
    path: PathBuf,
    size_bytes: u64,
    age_days: u64,
    reason: String,
}

fn scan_filesystem(roots: &[&str], dna: &Dna) -> Vec<Victim> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let mut victims = Vec::new();

    for root in roots {
        if !Path::new(root).exists() { continue; }

        for entry in WalkDir::new(root)
            .max_depth(6)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let p = entry.path();
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
            let filename = p.file_name().and_then(|f| f.to_str()).unwrap_or("").to_lowercase();

            let is_bloat_ext = dna.bloat_extensions.iter().any(|e| e == &ext);
            let is_bloat_name = (filename.starts_with('.') && filename.len() > 1)
                || filename == "thumbs.db" || filename == "desktop.ini";

            if !is_bloat_ext && !is_bloat_name { continue; }

            let meta = match entry.metadata() { Ok(m) => m, Err(_) => continue };
            let age_days = meta.modified().ok()
                .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
                .map(|d| (now - d.as_secs()) / 86400)
                .unwrap_or(0);

            if age_days < dna.min_age_days { continue; }

            let size_bytes = meta.len();
            if size_bytes < (512.0 * (1.0 - dna.aggression)) as u64 { continue; }

            let reason = if is_bloat_ext {
                format!("bloat extension `.{}`", ext)
            } else {
                "hidden junk file".into()
            };

            victims.push(Victim { path: p.to_path_buf(), size_bytes, age_days, reason });
        }
    }

    victims.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    victims
}

fn scan_zombie_processes(sys: &System) -> Vec<(u32, String, f32)> {
    sys.processes()
        .iter()
        .filter(|(_, p)| p.cpu_usage() == 0.0 && p.memory() > 100_000)
        .map(|(pid, p)| (pid.as_u32(), p.name().to_string(), p.memory() as f32 / 1024.0))
        .collect()
}

fn run_generation(dna: &Dna, dry_run: bool, sys: &System) -> (u64, u128) {
    println!(
        "\n{}  {} {}",
        "⚡".yellow(),
        format!("GENERATION {}", dna.generation).bold().cyan(),
        format!("(aggression: {:.0}%  min_age: {}d)", dna.aggression * 100.0, dna.min_age_days).dimmed()
    );
    println!(
        "   Extensions: [{}]",
        dna.bloat_extensions.join(", ").dimmed()
    );

    let start = std::time::Instant::now();
    let victims = scan_filesystem(&["/tmp", "/var/tmp", "/var/log"], dna);
    let total_bytes: u64 = victims.iter().map(|v| v.size_bytes).sum();

    println!(
        "   Found {} victims — {:.2} MB of bloat",
        victims.len().to_string().red().bold(),
        total_bytes as f64 / 1_048_576.0
    );

    for v in victims.iter().take(5) {
        println!(
            "   {} {} ({} KB, {}d old) — {}",
            "→".red(),
            v.path.display().to_string().dimmed(),
            v.size_bytes / 1024,
            v.age_days,
            v.reason.yellow()
        );
    }
    if victims.len() > 5 {
        println!("   {} {} more...", "  +".dimmed(), victims.len() - 5);
    }

    let zombies = scan_zombie_processes(sys);
    if !zombies.is_empty() {
        println!("\n   {} Idle memory hogs:", "🧟".normal());
        for (pid, name, mem_kb) in zombies.iter().take(3) {
            println!("   → PID {} `{}` — {:.1} MB idle", pid, name.yellow(), mem_kb / 1024.0);
        }
    }

    let mut freed = 0u64;
    if !dry_run {
        for v in &victims {
            if fs::remove_file(&v.path).is_ok() {
                freed += v.size_bytes;
            }
        }
        println!("\n   {} Freed {:.2} MB", "✓".green().bold(), freed as f64 / 1_048_576.0);
    } else {
        freed = total_bytes;
        println!("\n   {} DRY RUN — nothing deleted. Pass --evolve to unleash.", "☁ ".blue());
    }

    (freed, start.elapsed().as_millis())
}

fn simulate_spread(dna: &Dna) {
    println!("\n{}", "─── REPLICATION (SIMULATED) ────────────────────".dimmed());
    for host in &["192.168.1.101", "192.168.1.102", "192.168.1.103"] {
        println!(
            "   {} Gen-{} DNA → {} {}",
            "→".cyan(), dna.generation, host.yellow(),
            "[no actual network call]".dimmed()
        );
    }
    println!("   In production: rsync self + dna.json via SSH (opt-in per host).");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dry_run = !args.contains(&"--evolve".to_string());
    let generations: u32 = args.iter()
        .find(|a| a.starts_with("--generations="))
        .and_then(|a| a.split('=').nth(1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(3);

    println!("{}", "
  ██████╗  █████╗ ██████╗ ██╗    ██╗██╗███╗   ██╗██╗ █████╗ ███╗
  ██╔══██╗██╔══██╗██╔══██╗██║    ██║██║████╗  ██║██║██╔══██╗████╗
  ██║  ██║███████║██████╔╝██║ █╗ ██║██║██╔██╗ ██║██║███████║██╔██╗
  ██║  ██║██╔══██║██╔══██╗██║███╗██║██║██║╚██╗██║██║██╔══██║██║╚██╗
  ██████╔╝██║  ██║██║  ██║╚███╔███╔╝██║██║ ╚████║██║██║  ██║██║ ╚██╗
  ╚═════╝ ╚═╝  ╚═╝╚═╝  ╚═╝ ╚══╝╚══╝ ╚═╝╚═╝  ╚═══╝╚═╝╚═╝  ╚═╝╚═╝

          S U R V I V A L   O F   T H E   F A S T E S T  v0.1.0
    ".cyan().bold());

    if dry_run {
        println!("{}", "  MODE: DRY RUN (safe). Pass --evolve to actually clean.\n".yellow().bold());
    } else {
        println!("{}", "  MODE: LIVE — files WILL be deleted. You asked for this. 😈\n".red().bold());
    }
    println!("  Generations to run: {}\n", generations);

    let mut sys = System::new_all();
    sys.refresh_all();

    let mut dna = Dna::genesis();
    let mut history: Vec<(u32, f64, f64)> = Vec::new();

    for _ in 0..generations {
        let (freed, elapsed) = run_generation(&dna, dry_run, &sys);
        let fitness = if elapsed > 0 { freed as f64 / elapsed as f64 } else { 0.0 };

        println!(
            "\n   {} Gen {} fitness: {:.2} bytes/ms",
            "📊".normal(), dna.generation, fitness
        );

        history.push((dna.generation, freed as f64 / 1_048_576.0, fitness));
        dna = dna.evolve(freed, elapsed);
        sys.refresh_all();

        if dna.generation <= generations {
            println!("\n{}", "  Evolving DNA...".dimmed());
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
    }

    println!("\n{}", "─── EVOLUTION SUMMARY ─────────────────────────".bold());
    println!("  Gen │ Freed (MB) │  Fitness (bytes/ms)");
    println!("  ────┼────────────┼────────────────────");
    for (gen, freed_mb, fit) in &history {
        println!("  {:>3} │ {:>9.2}  │  {:.2}", gen, freed_mb, fit);
    }

    println!("\n{}", "  Surviving DNA:".bold());
    println!("    Aggression : {:.0}%", dna.aggression * 100.0);
    println!("    Min age    : {} days", dna.min_age_days);
    println!("    Extensions : {}", dna.bloat_extensions.join(", "));

    simulate_spread(&dna);

    println!("\n{}\n", "  The cleaner has evolved. Run again to continue the lineage. 😈".cyan().bold());
}
