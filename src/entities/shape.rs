use std::f64::consts::PI;
use dxf::{Point, entities};

pub trait Endpoint {
    fn start(&self) -> Option<Point>;
    fn end(&self) -> Option<Point>;
}

pub trait Reversible {
    fn revert(&self) -> Self;
}


#[derive(Clone)]
pub enum Shape {
    Line(RShape<entities::Line>),
    Spline(RShape<entities::Spline>),
    Polyline(RShape<entities::Polyline>),
    LwPolyline(RShape<entities::LwPolyline>),
    Vertex(RShape<entities::Vertex>),
    Arc(RShape<entities::Arc>),
    Circle(RShape<entities::Circle>),
    MLine(RShape<entities::MLine>),
}

#[derive(Clone)]
pub struct RShape<T> 
where 
    T: Clone + Endpoint
{
    pub shape: T,
    pub reversed: bool,
}

impl<T> RShape<T>
where 
    T: Clone + Endpoint
{
    pub fn new(shape: T) -> Self{
        Self { shape, reversed: false }
    }

    fn start(&self) -> Option<Point> {
        if self.reversed {
            self.shape.end()
        } else {
            self.shape.start()
        }
    }

    fn end(&self) -> Option<Point> {
        if self.reversed {
            self.shape.start()
        } else {
            self.shape.end()
        }
    }

    fn revert(&self) -> Self {
        Self{
            shape:self.shape.clone(),
            reversed: !self.reversed,
        }
    }
}


impl Endpoint for Shape {
    fn start(&self) -> Option<Point> {
        match self {
            Shape::Line(elt) => elt.start(),
            Shape::Spline(elt) => elt.start(),
            Shape::Polyline(elt) => elt.start(),
            Shape::LwPolyline(elt) => elt.start(),
            Shape::Vertex(elt) => elt.start(),
            Shape::Arc(elt) => elt.start(),
            Shape::Circle(elt) => elt.start(),
            Shape::MLine(elt) => elt.start(),
        }
    }

    fn end(&self) -> Option<Point> {
        match self {
            Shape::Line(elt) => elt.end(),
            Shape::Spline(elt) => elt.end(),
            Shape::Polyline(elt) => elt.end(),
            Shape::LwPolyline(elt) => elt.end(),
            Shape::Vertex(elt) => elt.end(),
            Shape::Arc(elt) => elt.end(),
            Shape::Circle(elt) => elt.end(),
            Shape::MLine(elt) => elt.end(),
        }
    }
}

impl Reversible for Shape {
    fn revert(&self) -> Self {
        match self {
            Shape::Line(elt) => Shape::Line(elt.revert()),
            Shape::Spline(elt) => Shape::Spline(elt.revert()),
            Shape::Polyline(elt) => Shape::Polyline(elt.revert()),
            Shape::LwPolyline(elt) => Shape::LwPolyline(elt.revert()),
            Shape::Vertex(elt) => Shape::Vertex(elt.revert()),
            Shape::Arc(elt) => Shape::Arc(elt.revert()),
            Shape::Circle(elt) => Shape::Circle(elt.revert()),
            Shape::MLine(elt) => Shape::MLine(elt.revert()),
        }
    }
}

impl Endpoint for entities::Line {
    fn start(&self) -> Option<Point> {
        Some(self.p1.clone())
    }

    fn end(&self) -> Option<Point> {
        Some(self.p2.clone())
    }
}

impl Endpoint for entities::Spline {
    fn start(&self) -> Option<Point> {
        self.control_points.first().cloned()
    }

    fn end(&self) -> Option<Point> {
        self.control_points.last().cloned()
    }
}

impl Endpoint for entities::Polyline {
    fn start(&self) -> Option<Point> {
        self.vertices().next().and_then(|first| first.start())
    }

    fn end(&self) -> Option<Point> {
        self.vertices().last().and_then(|last| last.start())
    }
}

impl Endpoint for entities::LwPolyline {
    fn start(&self) -> Option<Point> {
        self.vertices.first().map(|first| Point{
            x: first.x,
            y: first.y,
            z: 0.0,
        })
    }

    fn end(&self) -> Option<Point> {
        self.vertices.last().map(|last| Point{
            x: last.x,
            y: last.y,
            z: 0.0,
        })
    }
}

impl Endpoint for entities::Vertex {
    fn start(&self) -> Option<Point> {
        Some(self.location.clone())
    }

    fn end(&self) -> Option<Point> {
        Some(self.location.clone())
    }
}

impl Endpoint for entities::Arc {
    fn start(&self) -> Option<Point> {
        Some(Point{
            x: (self.start_angle * PI / 180.0).cos() * self.radius + self.center.x,
            y: (self.start_angle * PI / 180.0).sin() * self.radius + self.center.y,
            z: 0.0,
        })
    }

    fn end(&self) -> Option<Point> {
        Some(Point{
            x: (self.end_angle * PI / 180.0).cos() * self.radius + self.center.x,
            y: (self.end_angle * PI / 180.0).sin() * self.radius + self.center.y,
            z: 0.0,
        })
    }
}

impl Endpoint for entities::Circle {
    fn start(&self) -> Option<Point> {
        Some(Point {
            x: self.center.x + self.radius,
            y: self.center.y,
            z: 0.0,
        })
    }

    fn end(&self) -> Option<Point> {
        Some(Point {
            x: self.center.x + self.radius,
            y: self.center.y,
            z: 0.0,
        })
    }
}

impl Endpoint for entities::MLine {
    fn start(&self) -> Option<Point> {
        self.vertices.first().cloned()
    }
    
    fn end(&self) -> Option<Point> {
        self.vertices.last().cloned()
    }
}
