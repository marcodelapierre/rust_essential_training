#[derive(Debug)]
#[derive(Clone)]
struct Shuttle {
    name: String,
    crew_size: u8,
    propellant: f64
}

impl Shuttle {
    fn get_name(&self) -> &str {
        return &self.name;
    }

    fn add_fuel(&mut self, fuel: f64) {
        self.propellant += fuel;
    }

    fn new(name: &str) -> Shuttle {
        return Shuttle{
            name: String::from(name),
            crew_size: 7,
            propellant: 0.0
        };
    }
}

struct Color (u8, u8, u8); // RGB
struct Point (u8, u8, u8); // XYZ

fn get_y(p: Point) -> u8 {
    p.1
}

fn main() {
    let mut vehicle = Shuttle {
        name: String::from("Tasmania"),
        crew_size: 7,
        propellant: 12000.0
    };

    let vehicle2 = Shuttle {
        name: String::from("Torres"),
        ..vehicle
    };

    let vehicle3 = Shuttle {
        // gives error when using "vehicle", 
        // because String field gets borrowed to "vehicle3"
        //        ..vehicle
        ..vehicle.clone()
    };

    vehicle.crew_size = 6;

    println!("Vehicle name is {}", vehicle.name);

    println!("Vehicle is {:?}", vehicle);
    println!("Vehicle2 is {:?}", vehicle2);
    println!("Vehicle3 is {:?}", vehicle3);

    // methods
    println!("Vehicle name is {}", vehicle.get_name());
    println!("Vehicle propellant is {}", vehicle.propellant);
    vehicle.add_fuel(4000.0);
    println!("Vehicle propellant is {}", vehicle.propellant);

    // associated functions
    let vehicle4 = Shuttle::new("Vic Park");
    println!("Vehicle4 is {:?}", vehicle4);

    // tuple structs
    let red = Color(255,0,0);
    println!("1st field is {}", red.0);

    let point1 = Point(1,2,3);

    //println!("Y is {}", get_y(red));
    println!("Y is {}", get_y(point1));
}
