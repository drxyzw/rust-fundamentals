enum Shape {
    Circle(f64),
    Square(f64),
}

fn main() {
    let shapes = vec![Shape::Circle(5.), Shape::Square(3.), Shape::Circle(2.)];
    let total_area: f64 = shapes
        .iter()
        .map(|shape| match shape {
            Shape::Circle(radius) => std::f64::consts::PI * radius.powi(2),
            Shape::Square(length) => length.powi(2),
        })
        .sum();
    println!("Total area: {} sq. units", total_area);
}