mod entities;
mod gcode;
mod geometry;

use clap::{Parser, Subcommand};

use crate::{
    entities::path::get_paths,
    gcode::program::Program,
    geometry::{rectangle::Rectangle, surface::Surface},
};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None, name = "machining")]
struct Args {
    #[arg(short, long, default_value_t = 800.0, global = true, help = "feed in m/s")]
    feed: f64,

    #[arg(long, global = true, help = "deep in mm per race (optional)")]
    deep_per_race: Option<f64>,

    #[arg(short, long, default_value_t = 1.0, global = true, help = "total deep in mm")]
    deep: f64,

    #[arg(long, default_value_t = 0.1, global = true, help = "minimum distance between 2 points")]
    accuracy: f64,

    #[arg(long, default_value_t = 5.0, global = true, help = "tool position (mm) to move between paths")]
    security_z: f64,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Generate GCode for rooting from a DXF file
    Root {
        #[arg(long, help = "dxf file to load")]
        dxf: String,

        #[arg(short, long, help = "optional layer filter")]
        layers: Option<Vec<String>>,
    },
    /// Surface command
    Surface {
        #[arg(long, help = "rectangle to surface")]
        rect: Rectangle,

        #[arg(long, default_value_t = 2.0, help = "step over in mm")]
        step_over: f64,
    },
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    match args.command {
        Command::Root { dxf, layers } => {
            let parts = entities::load::load_file(dxf, &layers)?;

            println!(
                "{}",
                Program::new(
                    get_paths(parts, args.accuracy),
                    args.feed,
                    args.security_z,
                    args.deep,
                    args.deep_per_race,
                    args.accuracy
                )
            );
        }
        Command::Surface { rect, step_over } => {
            let surface = Surface {
                rect,
                step_over,
            };

            println!(
                "{}",
                Program::new(
                    vec![surface],
                    args.feed,
                    args.security_z,
                    args.deep,
                    args.deep_per_race,
                    args.accuracy
                )
            );
        }
    }

    Ok(())
}
