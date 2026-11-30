mod entities;

use clap::Parser;

use crate::entities::path::get_paths;


#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    // Input DXF filename
    #[arg(short, long)]
    dxf: String,
}


fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let parts = entities::shape::load_file(args.dxf)?;

    let paths = get_paths(parts);

    println!("found {} paths", paths.len());
    for path in paths {
        println!("  * {} segments", path.len());
    }

    Ok(())
}
