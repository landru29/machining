mod entities;
mod gcode;

use clap::Parser;

use crate::{
    entities::path::get_paths,
    gcode::path::Program,
};


#[derive(Parser, Debug)]
#[command(version, about, long_about = None, name="machining")]
struct Args {
    // Input DXF filename
    #[arg(long, help = "dxf file to load")]
    dxf: String,

    #[arg(short, long, help = "optional layer filter")]
    layers: Option<Vec<String>>,

    #[arg(short, long, default_value_t=800.0, help = "feed in m/s")]
    feed: f64,

    #[arg(long, default_value_t=5.0, help = "tool position (mm) to move between paths")]
    security_z: f64,

    #[arg(long, help = "deep in mm per race (optional)")]
    deep_per_race: Option<f64>,

    #[arg(short, long, default_value_t=1.0, help = "total deep in mm")]
    deep: f64,

    #[arg(long, default_value_t=0.1, help = "minimum distance between 2 points")]
    accuracy: f64
}


fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let parts = entities::load::load_file(args.dxf, &args.layers)?;

    println!("{}", Program::new(
        get_paths(parts, args.accuracy), 
        args.feed, 
        args.security_z, 
        args.deep,
        args.deep_per_race,
        args.accuracy
    ));

    Ok(())
}
