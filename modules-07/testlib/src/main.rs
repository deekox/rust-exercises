fn main() {
    let x = 32;
    let y = 64;
    let w = testlib::add(x, y);
    println!("testlib::add({x}, {y}) returned {w}");

    testlib::inner::inner_public_f();
}
