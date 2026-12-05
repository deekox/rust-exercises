pub mod inner;

pub fn add(left: u64, right: u64) -> u64 {
    private();
    left + right
}


fn private() {
    self::add(3, 4);
    println!("private()");
}

