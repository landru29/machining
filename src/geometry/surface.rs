use crate::geometry::{
    rectangle::Rectangle, 
    ring::Ring,
};

pub enum SurfaceType {
    Rectangle(Rectangle),
    Ring(Ring),
}

pub struct Surface {
    pub geometry: SurfaceType,
    pub step_over: f64,
}