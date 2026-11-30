use dxf::{entities, Point, Vector};
use std::f64::consts::PI;
use super::shape::PathPart;


pub trait Part {
    fn start(&self) -> Point;
    fn end(&self) -> Point;
    fn revert(&self) -> Self;
}

impl Part for PathPart {
    fn start(&self) -> Point {
        match self {
            PathPart::Line(elt) => elt.start(),
            PathPart::Spline(elt) => elt.start(),
            PathPart::Polyline(elt) => elt.start(),
            PathPart::LwPolyline(elt) => elt.start(),
            PathPart::Vertex(elt) => elt.start(),
            PathPart::Arc(elt) => elt.start(),
            PathPart::Circle(elt) => elt.start(),
            PathPart::MLine(elt) => elt.start(),
        }
    }

    fn end(&self) -> Point {
        match self {
            PathPart::Line(elt) => elt.end(),
            PathPart::Spline(elt) => elt.end(),
            PathPart::Polyline(elt) => elt.end(),
            PathPart::LwPolyline(elt) => elt.end(),
            PathPart::Vertex(elt) => elt.end(),
            PathPart::Arc(elt) => elt.end(),
            PathPart::Circle(elt) => elt.end(),
            PathPart::MLine(elt) => elt.end(),
        }
    }

    fn revert(&self) -> Self {
        match self {
            PathPart::Line(elt) => PathPart::Line(elt.revert()),
            PathPart::Spline(elt) => PathPart::Spline(elt.revert()),
            PathPart::Polyline(elt) => PathPart::Polyline(elt.revert()),
            PathPart::LwPolyline(elt) => PathPart::LwPolyline(elt.revert()),
            PathPart::Vertex(elt) => PathPart::Vertex(elt.revert()),
            PathPart::Arc(elt) => PathPart::Arc(elt.revert()),
            PathPart::Circle(elt) => PathPart::Circle(elt.revert()),
            PathPart::MLine(elt) => PathPart::MLine(elt.revert()),
        }
    }
}

impl Part for entities::Line {
    fn start(&self) -> Point {
        self.p1.clone()
    }

    fn end(&self) -> Point {
        self.p2.clone()
    }

    fn revert(&self) -> Self {
        Self{
            thickness: self.thickness,
            p1: self.p2.clone(),
            p2: self.p1.clone(),
            extrusion_direction: self.extrusion_direction.clone(),
        }
    }
}

impl Part for entities::Spline {
    fn start(&self) -> Point {
        if let Some(first) = self.control_points.first() {
            return first.clone();
        }

        Point::default()
    }

    fn end(&self) -> Point {
        if let Some(last) = self.control_points.last() {
            return last.clone();
        }

        Point::default()
    }

    fn revert(&self) -> Self {
        // TODO
        self.clone()
    }
}

impl Part for entities::Polyline {
    fn start(&self) -> Point {
        if let Some(first) = self.vertices().collect::<Vec<&entities::Vertex>>().first() {
            return first.start();
        }

        Point::default()
    }

    fn end(&self) -> Point {
        if let Some(last) = self.vertices().collect::<Vec<&entities::Vertex>>().last() {
            return last.start();
        }

        Point::default()
    }

    fn revert(&self) -> Self {
        let mut vertices = self.__vertices_and_handles.clone();
        vertices.reverse();
        Self {
            __seqend_handle: self.__seqend_handle,
            contains_vertices: self.contains_vertices,
            location: self.location.clone(),
            thickness: self.thickness,
            flags: self.flags,
            default_starting_width: self.default_ending_width,
            default_ending_width: self.default_starting_width,
            polygon_mesh_m_vertex_count: self.polygon_mesh_m_vertex_count,
            polygon_mesh_n_vertex_count: self.polygon_mesh_n_vertex_count,
            smooth_surface_m_density: self.smooth_surface_m_density,
            smooth_surface_n_density: self.smooth_surface_n_density,
            surface_type: self.surface_type,
            normal: self.normal.clone(),
            __vertices_and_handles: vertices,
        }
    }
}

impl Part for entities::LwPolyline {
    fn start(&self) -> Point {
        if let Some(first) = self.vertices.first() {
            return Point{
                x: first.x,
                y: first.y,
                z: 0.0,
            }
        }

        Point::default()
    }

    fn end(&self) -> Point {
        if let Some(last) = self.vertices.last() {
            return Point{
                x: last.x,
                y: last.y,
                z: 0.0,
            }
        }

        Point::default()
    }

    fn revert(&self) -> Self {
        let mut vertices = self.vertices.clone();
        vertices.reverse();
        Self {
            flags: self.flags,
            constant_width: self.constant_width,
            thickness: self.thickness,
            vertices,
            extrusion_direction: self.extrusion_direction.clone(),
        }
    }
}

impl Part for entities::Vertex {
    fn start(&self) -> Point {
        self.location.clone()
    }

    fn end(&self) -> Point {
        self.location.clone()
    }

    fn revert(&self) -> Self {
        self.clone()
    }
}

impl Part for entities::Arc {
    fn start(&self) -> Point {
        Point{
            x: (self.start_angle * PI / 180.0).cos() * self.radius + self.center.x,
            y: (self.start_angle * PI / 180.0).sin() * self.radius + self.center.y,
            z: 0.0,
        }
    }

    fn end(&self) -> Point {
        Point{
            x: (self.end_angle * PI / 180.0).cos() * self.radius + self.center.x,
            y: (self.end_angle * PI / 180.0).sin() * self.radius + self.center.y,
            z: 0.0,
        }
    }

    fn revert(&self) -> Self {
        Self {
            thickness: self.thickness,
            center: self.center.clone(),
            radius: self.radius,
            normal: Vector::z_axis(),
            start_angle: self.end_angle,
            end_angle: self.start_angle,
        }
    }
}

impl Part for entities::Circle {
    fn start(&self) -> Point {
        Point {
            x: self.center.x - self.radius,
            y: self.center.y,
            z: 0.0,
        }
    }

    fn end(&self) -> Point {
        Point {
            x: self.center.x - self.radius,
            y: self.center.y,
            z: 0.0,
        }
    }

    fn revert(&self) -> Self {
        self.clone()
    }
}

impl Part for entities::MLine {
    fn start(&self) -> Point {
        if let Some(first) = self.vertices.first() {
            return first.clone();
        }

        Point::default()
    }
    
    fn end(&self) -> Point {
        if let Some(last) = self.vertices.last() {
            return last.clone();
        }

        Point::default()
    }

    fn revert(&self) -> Self {
        let mut output = self.clone();
        output.start_point = self.end();
        output.vertices.reverse();

        output
    }
}
