// src/lib.rs



pub mod a {
     pub mod b {
	pub fn f() {}
    }
}

use a::b::f as fuck;
// use a::b::f as fuck;

#[allow(dead_code)]
fn f() {
    a::b::f();
    fuck();
}
#[allow(dead_code)]
fn pf() {}
/*
mod l1a {
    fn f() { // l1a::f
	// **** crate root
	crate::f();
	crate::pf();
	
	// **** same module
	f();  
	pf();
	
	// **** sub-module / child module
	// self::l2a::f(); // f is private
	self::l2a::pf();
	
	// **** sub-sub-module / grand-child module
	// self::l2a::l3::f(); // l3 is private
	// self::l2a::l3::pf(); // l3 is private
	
	// **** different module defined at the same level
	// crate::l1b::f(); // f is private
	crate::l1b::pf();

	// **** <<different module defined at the same level>>::inner_module
	// crate::l1b::l2::f(); // l2 is private
	// crate::l1b::l2::pf(); // l2 is private
    }
    pub fn pf() {} // l1a::pf
    
    mod l2a {
        fn f() { // l1a::l2a::f
	    crate::f();
	    crate::pf();
	    self::f();
	    self::pf();

	    crate::l1a::f();
	    crate::l1a::pf();
	    // self::l3::f(); // f is private
	    self::l3::pf();

	    // self::l3::l4::f(); // l4 is private
	    // self::l3::l4::pf(); // l4 is private

	    crate::l1a::l2b::pf();
	    // crate::l1a::l2b::f(); // f is private

	    // crate::l1a::l2b::l3::pf(); // l3 is private
	    // crate::l1a::l2b::l3::f(); // l3 is private

	    // crate::l1b::f(); // f is private
	    crate::l1b::pf();

	    // crate::l1b::l2::f(); // l2 is private
	    // crate::l1b::l2::pf(); // l2 is private
	}
	pub fn pf() {}
        mod l3 {
	    fn f() {
		// crate::l1a::l2b::f();  // f is private
		crate::l1a::l2b::pf();
	    }
            pub fn pf() {}
	    mod l4 {
		fn f() {  // l1a
		    crate::f();
		    crate::l1a::f();
		    // crate::l1a::l2b::f(); // private function
		    
		}
		pub fn pf() {}
            }
        }
    }
    
    mod l2b {
	pub fn pf() {}
        fn f() {
	    crate::f();
            crate::l1a::f();
            // crate::l1a::l2a::l3::pub_f();  // module l3 is private
            // crate::l1a::l2a::f(); // f is private
            // crate::l1b::l2a::f(); // l2a is private (f is not publicly re-exported)
        }
	mod l3 {
	    fn f() {}
	    fn pf() {
		crate::l1b::pf();
	    }
	}
    }

}
mod l1b {
    fn f() {}
    pub fn pf() {}
    mod l2 {	
	fn f() {}
	pub fn pf() {}
    }
}
*/
