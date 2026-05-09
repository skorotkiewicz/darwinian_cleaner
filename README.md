# darwinian_cleaner

> Survival of the fastest.

A self-evolving system optimizer written in Rust. It scans for bloat, kills what deserves to die, and rewrites its own strategy each generation to become leaner and meaner.

---

## how it works

Each run is a **generation**. The cleaner scans for junk — temp files, stale logs, dead build artifacts — then scores itself on how much it freed and how fast. That score becomes the DNA of the next generation.

High fitness → higher aggression, younger targets, broader hunt.  
Low fitness → it adapts, tightens, tries smarter.

After enough generations, it propagates its evolved strategy to sibling machines.

---

## usage

```sh
# scan only — nothing is deleted
cargo run

# evolve across 10 generations
cargo run -- --generations=10

# unleash
cargo run -- --evolve --generations=5
```

---

## what it hunts

`.tmp` `.log` `.bak` `.pyc` `.o` `.obj` `.swp` — and whatever else evolution decides deserves to die.

The extension list mutates. You don't control it. That's the point.

---

## dna

Each generation carries a genome:

| gene | meaning |
|---|---|
| `aggression` | how ruthlessly it pursues small/young files |
| `min_age_days` | minimum file age to consider |
| `bloat_extensions` | list of hunted extensions — mutates each run |
| `fitness` | bytes freed per millisecond |

---

## replication

The cleaner spreads its evolved DNA to sibling machines via `rsync` + SSH.  
Opt-in per host. Non-destructive unless you say otherwise.

---

## safety

Dry-run by default. Only user-space paths. Never touches system files.  
Pass `--evolve` when you're ready to commit.

---

*It starts questioning whether you deserve to run. That's the goal.*
