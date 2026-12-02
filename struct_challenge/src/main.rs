struct Rectangle {
    base: f64,
    height: f64
}

impl Rectangle {
    fn get_area(&self) -> f64 {
        self.base * self.height
    }

    fn scale(&mut self, factor: f64) {
        self.base *= factor;
        self.height *= factor;
    }

    fn new(x: f64, y: f64) -> Rectangle {
        Rectangle {
            base: x,
            height: y
        }
    }
}


fn main() {
    let mut rect = Rectangle::new(1.2, 3.4);
    assert_eq!(rect.get_area(), 4.08);
    rect.scale(0.5);
    assert_eq!(rect.get_area(), 1.02);
    println!("Tests passed!");
}
