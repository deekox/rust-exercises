fn f() {
    // a::f();
}


mod a {
    mod b {
	mod c {
	    fn f_c() {
		crate::f();
		crate::a::f_a();
		crate::a::b::f_b();
		// d::f_d();
		// d::e::f();
		crate::a::b::c2::f_c2();
		let x = crate::a::b::Ojezu;
	    }
	    mod d {
		fn f_d() {
		    let x = crate::a::b::Ojezu;
		}
		mod e {
		    fn f() {}
		}
	    }
	}
	struct Ojezu;
	mod c2 {
	    pub fn f_c2() {}
	}
	fn f_b() {
	    // c::f_c();
	}
    }
    mod b2 {
	fn f() {}
    }
    fn f_a() {
	// b::c::f();
    }
}
