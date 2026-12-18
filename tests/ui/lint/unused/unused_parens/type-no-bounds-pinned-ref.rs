//@ run-rustfix
//@ check-pass

#![feature(pin_ergonomics)]
#![allow(dead_code, incomplete_features)]
#![warn(unused_parens)]

trait A {}

type Multi = &'static pin const (dyn A + Send);
type Single = &'static pin const (dyn A);
//~^ WARN unnecessary parentheses around type
type InTraitObj = Box<dyn Fn() -> &'static pin const (dyn A) + Send>;

fn main() {}
