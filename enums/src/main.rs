#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64, f64)
}

impl Shape {
    fn get_perimeter(&self) -> f64 {
//        match *self {    // equivalent
        match self {
            Shape::Circle(r) => 2.0 * r * std::f64::consts::PI,
            Shape::Rectangle(w,h) => 2.0 * (w + h),
            Shape::Triangle(a,b,c) => a + b + c
        }
    }
}
fn main() {
    let my_shape = Shape::Rectangle(1.2, 3.4);
    println!("my_shape is {:?}", my_shape);

    match my_shape {
        Shape::Circle(r) => println!("Circle with radius {}", r),
        Shape::Rectangle(w,h) => println!("{} by {} Rectangle", w,h),
        Shape::Triangle(a,b,c) => println!("Triangle with sides {}, {}, {}", a,b,c)
    }

    let my_number = 4u8;

    let result = match my_number {
        0 => "zero",
        1 => "one",
        2 => "two",
        3 => "three",
        _ => {
            println!("{} did not match", my_number);
            "something else"
        }
    };
    println!("result is {}", result);

    println!("my_shape has perimeter {}", my_shape.get_perimeter());

    let countdown = [5, 4, 3, 2, 1];
    //let number = countdown[5];
    let number = countdown.get(5);
    println!("number is {:?}", number);
    let number = countdown.get(3);
    println!("number is {:?}", number);
    let number = countdown.get(5);

    let number = number.unwrap_or(&0) + 1;
    println!("number is {}", number);

    let number = countdown.get(5);
    let number = match number {
        Some(number) => number + 1,
        None => 0
    };
    println!("number is {}", number);

    let number = Some(13);
    // verbose way
    match number {
        Some(13) => println!("thirteen"),
        _ => ()
    }
    // more concise way
    if let Some(13) = number {
        println!("thirteen");
    }
}
