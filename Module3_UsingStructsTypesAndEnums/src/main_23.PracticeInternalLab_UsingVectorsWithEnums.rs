#[derive(Debug)]
enum Shape {
    Circle(f64),
    Square(f64),
    Triangle(f64),
}

fn largest_shape(vec: Vec<Shape>) -> Shape{
    let mut max_area: f64 = 0.0;
    let mut max_shape = Shape::Circle(0.);
    for shape in vec {
        let area = match shape {
            Shape::Circle(shape) => std::f64::consts::PI * shape.powi(2),
            Shape::Square(shape) => shape.powi(2),
            Shape::Triangle(shape) => shape.powi(2) * 3.0_f64.sqrt() / 4.,
        };
        if area > max_area {
            max_area = area;
            max_shape = shape;
        }
    }
    return max_shape
}
fn main() {
    let shapes = vec![Shape::Circle(5.), Shape::Square(3.), Shape::Triangle(2.)];
    let total_area: f64 = shapes
        .iter()
        .map(|shape| match shape {
            Shape::Circle(radius) => std::f64::consts::PI * radius.powi(2),
            Shape::Square(length) => length.powi(2),
            Shape::Triangle(length) => length.powi(2) * 3.0_f64.sqrt() / 4.,
        })
        .sum();
    println!("Total area: {} sq. units", total_area);
    println!("Max shape: {:?}", largest_shape(shapes))
}