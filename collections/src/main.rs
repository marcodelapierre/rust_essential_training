use std::collections::HashMap;

fn main() {
    let mut astronauts: Vec<String> = Vec::new();
    astronauts.push(String::from("Shepard"));
    astronauts.push(String::from("Grissom"));
    astronauts.push(String::from("Glenn"));
    println!("astronauts is {:?}", astronauts);

    let last = astronauts.pop();
    println!("last is {:?}", last);

    let third = astronauts.get(2);
    println!("third is {:?}", third);

    let countdown = vec![5,4,3,2,1,0];

    let mut missions_flown = HashMap::new();
    missions_flown.insert("Hadfield", 3);
    missions_flown.insert("Hurley", 3);
    missions_flown.insert("Barron", 0);
    missions_flown.insert("Barron", 1);
    missions_flown.entry("Stone").or_insert(2);
    let new_barron = missions_flown.entry("Barron").or_insert(0);
    *new_barron += 1;
    println!("missions_flown is {:?}", missions_flown);

    let barron_missions = missions_flown.get("Barron");
    println!("barron_missions is {:?}", barron_missions);
}
