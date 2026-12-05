

pub fn inner_public_f() {
    println!("inner_public_f()");
    crate::private();
    // testlib::add(1, 2);
    sibling()
}


fn sibling() {
    println!("sibling");
    f1();
    f2();
}

fn f1() {
    println!("one::f1()");
    self::f2();
}

fn f2() {
    println!("two::f2()");
    self::f1();
}

