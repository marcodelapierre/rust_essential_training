use std::mem;

fn get_biggest<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

#[derive(Debug)]
struct Shuttle {
    name: String,
    crew_size: u8,
    propellant: f64
}

#[derive(Debug)]
struct Rectangle<T> {
    base: T,
    height: T
}

impl<T> Rectangle<T> {
    fn get_base(&self) -> &T {
        &self.base
    }
}

impl Rectangle<u16> {
    fn get_perimeter(&self) -> u16 {
        2 * (self.base + self.height)
    }
}

#[derive(Debug)]
struct RectangleFlex<T, U> {
    base: T,
    height: U
}

fn main() {
    let shape1 = Rectangle{ base: 12.0, height: 8.0 };
    let shape2 = Rectangle{ base: 4u8, height: 6u8 };
    println!("Shape1 is {:?}", shape1);
    println!("Shape2 is {:?}", shape2);

    let shape3 = RectangleFlex{ base: 4, height: 6.2 };
    println!("Shape3 is {:?}", shape3);

    let shape4 = Rectangle{ base: 4u16, height: 6u16 };
    let shape5 = Rectangle{ base: 8u16, height: 6u16 };

    println!("Shape 2 base is {}", shape2.get_base());
    println!("Shape 4 perimeter is {}", shape4.get_perimeter());

    println!("biggest is {}", get_biggest(1, 3));
    println!("biggest is {}", get_biggest(12.1, 2.9));
    println!("biggest is {}", get_biggest('a', 'b'));
    println!("biggest is {}", get_biggest("Zio", "Sergio"));
    //println!("biggest is {}", get_biggest(shape4, shape5));

    // boxes
    let vehicle = Shuttle {
        name: String::from("Tasmania"),
        crew_size: 7,
        propellant: 12000.0
    };

    println!("vehicle size on stack: {} bytes", mem::size_of_val(&vehicle));
    println!("vehicle.name string size on heap: {} bytes", mem::size_of_val(&*vehicle.name));

    let boxed_vehicle: Box<Shuttle> = Box::new(vehicle);
    //println!("vehicle size on stack: {} bytes", mem::size_of_val(&vehicle));
    println!("boxed_vehicle size on stack: {} bytes", mem::size_of_val(&boxed_vehicle));
    println!("boxed_vehicle size on heap: {} bytes", mem::size_of_val(&*boxed_vehicle));
    println!("boxed_vehicle.name string size on heap: {} bytes", mem::size_of_val(&*boxed_vehicle.name));
    println!("! boxed_vehicle.name pointer size on heap: {} bytes", mem::size_of_val(&boxed_vehicle.name));
    println!("! boxed_vehicle.crew_size size on heap: {} bytes", mem::size_of_val(&boxed_vehicle.crew_size));
    println!("! boxed_vehicle.propellant size on heap: {} bytes", mem::size_of_val(&boxed_vehicle.propellant));

    let unboxed_vehicle: Shuttle = *boxed_vehicle;
    println!("unboxed_vehicle size on stack: {} bytes", mem::size_of_val(&unboxed_vehicle));
    println!("unboxed_vehicle.name string size on stack: {} bytes", mem::size_of_val(&*unboxed_vehicle.name));

    println!("unboxed_vehicle memory address on stack: {:p}", &unboxed_vehicle);

    let zio1 = "zio1";
    println!("zio1 address is {:p}", &zio1);
    let zio2 = "zio2";
    println!("zio2 address is {:p}", &zio2);
    let mut zio1 = "zioB";
    println!("zio1 address is {:p}", &zio1);
    zio1 = "zioC";
    println!("zio1 address is {:p}", &zio1);

    let box_number = Box::new(7.0);
    println!("box_number is {:1.1}", box_number);
}
