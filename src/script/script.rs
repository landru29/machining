use schemars::{schema_for, JsonSchema, Schema};
use serde::{Deserialize, Serialize};

use crate::{
    entities::{load, path::get_paths},
    gcode::program::Program,
    geometry::{
        rectangle::Rectangle,
        ring::Ring,
        surface::{Surface, SurfaceType},
    },
};

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Script {
    #[schemars(description = "feed in m/s")]
    feed: f64,

    #[schemars(description = "depth per race in mm")]
    deep_per_race: Option<f64>,

    #[schemars(description = "total depth in mm")]
    deep: f64,

    #[schemars(description = "tool position (mm) to move between paths")]
    security_z: f64,

    #[schemars(description = "commands to execute")]
    commands: Vec<Command>,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum Command {
    /// Generate GCode for rooting from a DXF file
    Root {
        #[schemars(description = "dxf file to load")]
        dxf: String,

        #[schemars(description = "optional layer filter")]
        layers: Option<Vec<String>>,

        #[schemars(description = "accuracy of the generated GCode")]
        accuracy: f64,
    },
    /// Surface command
    Rect {
        #[schemars(description = "rectangle to mill")]
        rect: Rectangle,

        #[schemars(description = "step over in mm")]
        step_over: f64,
    },
    /// Ring command
    Ring {
        #[schemars(description = "minimum radius of the ring")]
        min_radius: f64,

        #[schemars(description = "maximum radius of the ring")]
        max_radius: f64,

        #[schemars(description = "step over in mm")]
        step_over: f64,
    },
}


impl Script {
    /// Load a script from a JSON or YAML file.
    ///
    /// Both formats are tried regardless of the file extension: JSON first
    /// (so JSON files keep their usual error messages and semantics), then
    /// YAML, which is a superset of JSON.
    pub fn new_from_file(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;

        match serde_json::from_str(&content) {
            Ok(script) => Ok(script),
            Err(json_error) => match serde_yaml::from_str(&content) {
                Ok(script) => Ok(script),
                Err(yaml_error) => Err(anyhow::anyhow!(
                    "failed to parse '{path}' as JSON or YAML:\n  JSON: {json_error}\n  YAML: {yaml_error}"
                )),
            },
        }
    }

    pub fn schema() -> Schema {
        schema_for!(Script)
    }

    pub fn to_program(&self, accuracy: f64) -> anyhow::Result<Program> {
        let mut partlists: Vec<Box<dyn crate::gcode::code::Coder>> = Vec::new();

        for command in &self.commands {
            match command {
                Command::Root {
                    dxf,
                    layers,
                    accuracy,
                } => {
                    let parts = load::load_file(dxf, layers)?;
                    for part in get_paths(parts, *accuracy) {
                        partlists.push(Box::new(part));
                    }
                }
                Command::Rect { rect, step_over } => {
                    partlists.push(Box::new(Surface {
                        geometry: SurfaceType::Rectangle(*rect),
                        step_over: *step_over,
                    }));
                }
                Command::Ring {
                    min_radius,
                    max_radius,
                    step_over,
                } => {
                    partlists.push(Box::new(Surface {
                        geometry: SurfaceType::Ring(Ring {
                            min_radius: *min_radius,
                            max_radius: *max_radius,
                        }),
                        step_over: *step_over,
                    }));
                }
            }
        }

        Ok(Program::new(
            partlists,
            self.feed,
            self.security_z,
            self.deep,
            self.deep_per_race,
            accuracy,
        ))
    }
}
