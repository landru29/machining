use schemars::{schema_for, JsonSchema, Schema};
use serde::{Deserialize, Serialize};

use crate::{
    entities::{load, path::get_paths},
    gcode::{
        program::{Program, Routine},
        code::Coder,
    },
    geometry::{
        rectangle::Rectangle,
        ring::Ring,
        surface::{Surface, SurfaceType},
    },
};

fn default_deep() -> f64 {
    1.0
}

fn default_security_z() -> f64 {
    5.0
}

fn default_accuracy() -> f64 {
    0.1
}

fn default_step_over() -> f64 {
    2.0
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Script {
    #[schemars(description = "feed in mm/min")]
    feed: f64,

    #[schemars(description = "depth per race in mm", range(min = 0.0))]
    deep_per_race: Option<f64>,



    #[serde(default = "default_security_z")]
    #[schemars(description = "tool position (mm) to move between paths", range(min = 0.0))]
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

        #[serde(default = "default_accuracy")]
        #[schemars(description = "accuracy of the generated GCode", range(min = 0.0))]
        accuracy: f64,

        #[serde(default = "default_deep")]
        #[schemars(description = "total depth in mm", range(min = 0.0))]
        deep: f64,
    },
    /// Surface command
    Rect {
        #[schemars(description = "rectangle to mill")]
        rect: Rectangle,

        #[serde(default = "default_step_over")]
        #[schemars(description = "step over in mm", range(min = 0.0))]
        step_over: f64,

        #[serde(default = "default_deep")]
        #[schemars(description = "total depth in mm", range(min = 0.0))]
        deep: f64,
    },
    /// Ring command
    Ring {
        #[schemars(description = "minimum radius of the ring", range(min = 0.0))]
        min_radius: f64,

        #[schemars(description = "maximum radius of the ring", range(min = 0.0))]
        max_radius: f64,

        #[serde(default = "default_step_over")]
        #[schemars(description = "step over in mm", range(min = 0.0))]
        step_over: f64,

        #[serde(default = "default_deep")]
        #[schemars(description = "total depth in mm", range(min = 0.0))]
        deep: f64,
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
            Err(json_error) => match serde_yaml::from_str::<Self>(&content) {
                Ok(script) => Ok(script),
                // serde_yaml 0.9 represents enums with YAML tags (`!rect`). The
                // JSON schema, however, describes commands as singleton maps
                // (`rect: {...}`), so accept that form as well.
                Err(tagged_error) => {
                    let deserializer = serde_yaml::Deserializer::from_str(&content);
                    match serde_yaml::with::singleton_map_recursive::deserialize(deserializer) {
                        Ok(script) => Ok(script),
                        Err(map_error) => Err(anyhow::anyhow!(
                            "failed to parse '{path}' as JSON or YAML:\n  JSON: {json_error}\n  YAML: {tagged_error}\n  YAML (singleton-map commands): {map_error}"
                        )),
                    }
                }
            },
        }
    }

    pub fn schema() -> Schema {
        schema_for!(Script)
    }

    pub fn to_program(&self, _accuracy: f64) -> anyhow::Result<Program> {
        let mut routines: Vec<Routine> = Vec::new();

        for command in &self.commands {
            match command {
                Command::Root {
                    dxf,
                    layers,
                    accuracy,
                    deep,
                } => {
                    let parts = load::load_file(dxf, layers)?;
                    let coders: Vec<Box<dyn Coder>> = get_paths(parts, *accuracy)
                        .into_iter()
                        .map(|p| Box::new(p) as _)
                        .collect();
                    routines.push(Routine::new(coders, *deep, *accuracy));
                }
                Command::Rect {
                    rect,
                    step_over,
                    deep,
                } => {
                    routines.push(Routine::new(
                        vec![Box::new(Surface {
                            geometry: SurfaceType::Rectangle(*rect),
                            step_over: *step_over,
                        })],
                        *deep,
                        0.0,
                    ));
                }
                Command::Ring {
                    min_radius,
                    max_radius,
                    step_over,
                    deep,
                } => {
                    routines.push(Routine::new(
                        vec![Box::new(Surface {
                            geometry: SurfaceType::Ring(Ring {
                                min_radius: *min_radius,
                                max_radius: *max_radius,
                            }),
                            step_over: *step_over,
                        })],
                        *deep,
                        0.0,
                    ));
                }
            }
        }

        Ok(Program::new(
            routines,
            self.feed,
            self.security_z,
            self.deep_per_race,
        ))
    }
}