mod entities;
mod gcode;
mod geometry;
mod script;

use clap::{Parser, Subcommand};

use crate::{
    entities::path::get_paths,
    gcode::{
        program::{Program, Routine},
        code::Coder,
    },
    geometry::{
        rectangle::Rectangle,
        ring::Ring,
        surface::{Surface, SurfaceType},
    },
    script::script::Script,
};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None, name = "machining")]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    Mill {
        #[arg(short, long, default_value_t = 800.0, global = true, help = "feed in m/s")]
        feed: f64,

        #[arg(long, global = true, help = "deep in mm per race (optional)")]
        deep_per_race: Option<f64>,

        #[arg(short, long, default_value_t = 1.0, global = true, help = "total deep in mm")]
        deep: f64,

        #[arg(long, default_value_t = 5.0, global = true, help = "tool position (mm) to move between paths")]
        security_z: f64,

        #[command(subcommand)]
        command: MillCommand,
    },

    Script {


        #[command(subcommand)]
        command: ScriptCommand,
    }
}

#[derive(Subcommand, Debug)]
enum MillCommand {
    /// Generate GCode for rooting from a DXF file
    Root {
        #[arg(long, help = "dxf file to load")]
        dxf: String,

        #[arg(short, long, help = "optional layer filter")]
        layers: Option<Vec<String>>,

        #[arg(long, default_value_t = 0.1, global = true, help = "minimum distance between 2 points")]
        accuracy: f64,
    },
    /// Surface command
    Rect {
        #[arg(long, help = "rectangle to surface")]
        rect: Rectangle,

        #[arg(long, default_value_t = 2.0, help = "step over in mm")]
        step_over: f64,
    },
    /// Ring command
    Ring {
        #[arg(long, help = "minimum radius of the ring")]
        min_radius: f64,

        #[arg(long, help = "maximum radius of the ring")]
        max_radius: f64,

        #[arg(long, default_value_t = 2.0, help = "step over in mm")]
        step_over: f64,
    }
}

#[derive(Subcommand, Debug)]
enum ScriptCommand {
    /// Print the JSON Schema for script files
    Schema {},

    Run {
        #[arg(long, help = "script file to load")]
        filename: String,

        #[arg(long, default_value_t = 0.1, global = true, help = "minimum distance between 2 points")]
        accuracy: f64,
    },
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    match args.command {
        Command::Mill {
            feed,
            deep_per_race,
            deep,
            security_z,
            command,
        } => {
            handle_mill_command(command, feed, deep_per_race, deep, security_z)?;
        }
        Command::Script { command } => {
            handle_script_command(command)?;
        }
    }

    Ok(())
}

fn handle_mill_command(
    command: MillCommand,
    feed: f64,
    deep_per_race: Option<f64>,
    deep: f64,
    security_z: f64,
) -> anyhow::Result<()> {
    match command {
        MillCommand::Root {
            dxf,
            layers,
            accuracy,
        } => {
            let parts = entities::load::load_file(dxf, &layers)?;
            let coders: Vec<Box<dyn Coder>> = get_paths(parts, accuracy)
                .into_iter()
                .map(|p| Box::new(p) as _)
                .collect();

            let routines = vec![Routine::new(coders, deep, accuracy)];
            println!(
                "{}",
                Program::new(routines, feed, security_z, deep_per_race)
            );
        }
        MillCommand::Rect { rect, step_over } => {
            let surface: Box<dyn Coder> = Box::new(Surface {
                geometry: SurfaceType::Rectangle(rect),
                step_over,
            });

            let routines = vec![Routine::new(vec![surface], deep, 0.0)];
            println!(
                "{}",
                Program::new(routines, feed, security_z, deep_per_race)
            );
        }
        MillCommand::Ring {
            min_radius,
            max_radius,
            step_over,
        } => {
            let surface: Box<dyn Coder> = Box::new(Surface {
                geometry: SurfaceType::Ring(Ring {
                    min_radius,
                    max_radius,
                }),
                step_over,
            });

            let routines = vec![Routine::new(vec![surface], deep, 0.0)];
            println!(
                "{}",
                Program::new(routines, feed, security_z, deep_per_race)
            );
        }
    }

    Ok(())
}

fn handle_script_command(command: ScriptCommand) -> anyhow::Result<()> {
    match command {
        ScriptCommand::Schema {} => {
            println!("{}", serde_json::to_string_pretty(&Script::schema())?);
        }
        ScriptCommand::Run { filename, accuracy } => {
            let script = Script::new_from_file(&filename)?;
            let program = script.to_program(accuracy)?;
            println!("{}", program);
        }
    }

    Ok(())
}