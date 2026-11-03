fn main() {
    let elit: i32 = 1_337;
    let elit_as_i16: i16 = elit as i16;
    dbg!(elit_as_i16);
    let mitt_tal: f32 = 3.144;
    println!("{mitt_tal:.3}");
    let with_milk: bool = true;
    let with_sugar: bool = false;
    let is_my_type_of_coffee: bool = with_milk && with_sugar;
    let is_acceptable_coffee: bool = with_milk || with_sugar;
    let nummer: [i32; 4] = [1, 4, 6, 9];
    let values = (elit, mitt_tal, with_milk, nummer);
    dbg!(values);
}
