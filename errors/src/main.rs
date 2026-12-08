use std::fs;
use std::io;

fn read_and_combine(f1: &str, f2: &str) -> Result<String, io::Error> {
    let mut s1 = fs::read_to_string(f1)?;
    let s2 = fs::read_to_string(f2)?;
//    let s2 = match fs::read_to_string(f2) {
//        Ok(s) => s,
//        Err(e) => return Err(e)
//    };
    s1.push('\n');
    s1.push_str(&s2);
    Ok(s1)
}

fn main() {
    //panic!("Something is wrong!");

    // let countdown = [5,4,3,2,1,0];
    // for count in countdown.iter() {
    //     println!("T-minus {}", count);
    //     let x = 1 / count;
    // }

    ////let contents = fs::read_to_string("zio_sergio.txt").unwrap();
    //let contents = fs::read_to_string("zio_sergio.txt").expect("Dov'è lo zio?");
    //println!("contents is {}", contents);

    let result = fs::read_to_string("zio_sergio.txt");
    let contents = match result {
        Ok(message) => message,
        //Err(error) => String::from("Dov'è lo zio?")
        Err(error) => match error.kind() {
            io::ErrorKind::NotFound => String::from("EHI! File not Found."),
            io::ErrorKind::PermissionDenied => String::from("EHI! Permission Denied."),
            _ => panic!("EHI! Weird Error: {:?}.", error)
        }
    };
    println!("contents is {}", contents);

    let result = read_and_combine("planets.txt", "dwarf_planets.txt");
    match result {
        Ok(s) => println!("result is...\n{}", s),
        Err(e) => println!("There was an error: {}", e)
    };

}
