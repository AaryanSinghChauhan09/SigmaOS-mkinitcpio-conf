// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-mkinitcpio-conf <command>");
        eprintln!(
            "commands: hook-add hook-remove preset-add preset-render list save load render-hooks"
        );
        return Ok(());
    }

    // Load persisted config so mutations build on prior state; each CLI
    // invocation is a new process.
    let state_path = sigmaos_mkinitcpio_conf::MkinitcpioConfig::state_path();
    let mut cfg = if state_path.exists() {
        sigmaos_mkinitcpio_conf::MkinitcpioConfig::load_from(&state_path)?
    } else {
        sigmaos_mkinitcpio_conf::MkinitcpioConfig::new()
    };

    match args[0].as_str() {
        "hook-add" => {
            if args.len() != 3 {
                return Err("usage: sigmaos-mkinitcpio-conf hook-add <name> <stage>".into());
            }
            let hook = sigmaos_mkinitcpio_conf::Hook::new(&args[1], &args[2])?;
            cfg.add_hook(hook)?;
            cfg.save_to(&state_path)?;
            println!("hook '{}' added at stage '{}'", args[1], args[2]);
        }
        "hook-remove" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-mkinitcpio-conf hook-remove <name>".into());
            }
            cfg.remove_hook(&args[1])?;
            cfg.save_to(&state_path)?;
            println!("hook '{}' removed", args[1]);
        }
        "preset-add" => {
            if args.len() < 2 {
                return Err("usage: sigmaos-mkinitcpio-conf preset-add <name> [hooks...]".into());
            }
            let mut preset = sigmaos_mkinitcpio_conf::Preset::new(&args[1])?;
            for hook in &args[2..] {
                preset = preset.add_hook(hook);
            }
            cfg.add_preset(preset)?;
            cfg.save_to(&state_path)?;
            println!("preset '{}' added", args[1]);
        }
        "preset-render" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-mkinitcpio-conf preset-render <name>".into());
            }
            let rendered = cfg.render_preset(&args[1])?;
            println!("{}", rendered);
        }
        "list" => {
            println!("hooks:");
            for (name, hook) in &cfg.hooks {
                println!("  {} (stage: {})", name, hook.stage);
            }
            println!("presets:");
            for (name, preset) in &cfg.presets {
                println!("  {} (compression: {})", name, preset.compression.as_str());
            }
        }
        "save" => {
            cfg.save_to(&state_path)?;
            println!("config saved to {}", state_path.display());
        }
        "load" => {
            cfg = sigmaos_mkinitcpio_conf::MkinitcpioConfig::load_from(&state_path)?;
            println!(
                "config loaded from {} ({} hooks, {} presets)",
                state_path.display(),
                cfg.hooks.len(),
                cfg.presets.len()
            );
        }
        "render-hooks" => {
            println!("{}", cfg.render_hooks());
        }
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }

    Ok(())
}
