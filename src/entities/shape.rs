use std::path::Path;
use dxf::{Drawing, entities};
use anyhow::Result;



#[derive(Clone)]
pub enum PathPart {
    Line(entities::Line),
    Spline(entities::Spline),
    Polyline(entities::Polyline),
    LwPolyline(entities::LwPolyline),
    Vertex(entities::Vertex),
    Arc(entities::Arc),
    Circle(entities::Circle),
    MLine(entities::MLine),
}




pub fn load_file(filename: impl AsRef<Path>) -> Result<Vec<PathPart>>{
    let drawing = Drawing::load_file(filename)?;

    let mut output: Vec<PathPart> = vec![];

    for e in drawing.entities() {
        match e.specific {
            entities::EntityType::Line(ref line) => output.push(PathPart::Line(line.clone())),
            entities::EntityType::Spline(ref spline) => output.push(PathPart::Spline(spline.clone())),
            entities::EntityType::Polyline(ref polyline) => output.push(PathPart::Polyline(polyline.clone())),
            entities::EntityType::LwPolyline(ref polyline) => output.push(PathPart::LwPolyline(polyline.clone())),
            entities::EntityType::Vertex(ref vertex) => output.push(PathPart::Vertex(vertex.clone())),
            entities::EntityType::Arc(ref arc) => output.push(PathPart::Arc(arc.clone())),
            entities::EntityType::Circle(ref circle) => output.push(PathPart::Circle(circle.clone())),
            entities::EntityType::MLine(ref line) => output.push(PathPart::MLine(line.clone())),
            _ => {}
        };
    }

    Ok(output)
}

