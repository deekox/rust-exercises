enum Values {
    Dupa,
    Jaros(i32, i32),
}

fn main() {
    let x = Some(4);


    match x {
	Some(val) => println!("Some was {val}"),
	_ => (),
    }
    if let Some(val) = x {
	println!("Some was {val}");
    }

    let y = Values::Jaros(32, 64);
    match y {
	Values::Jaros(a, b) => println!("a: {a}, b: {b}"),
	_ => (),
    }
    if let Values::Jaros(a, _) = y {
	println!("a: {a}, b: _");
    }
}
