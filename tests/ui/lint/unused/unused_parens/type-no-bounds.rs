//@ run-rustfix
//@ check-pass

#![allow(dead_code, unused_variables)]
#![warn(unused_parens)]

trait A {}
trait B {
    type Item: Fn() -> (dyn A) + Send;
}

impl std::ops::Add<i32> for &dyn A {
    type Output = i32;
    fn add(self, rhs: i32) -> i32 {
        rhs
    }
}

type FnPtrMulti = fn() -> (dyn A + Send);
type FnPtrSingle = fn() -> (dyn A);
//~^ WARN unnecessary parentheses around type
type FnPtrNested = fn() -> ((dyn A + Send));
//~^ WARN unnecessary parentheses around type
type FnPtrInTraitObj = Box<dyn Fn() -> fn() -> (dyn A) + Send>;
type ParenRefInTraitObj = Box<dyn Fn() -> (&'static (dyn A)) + Send>;
//~^ WARN unnecessary parentheses around type
type NestedItem = Box<dyn Fn([u8; { struct S; 1 }]) -> (dyn A) + Send>;

fn generic_param<F: Fn() -> (dyn A + Send), G: Fn() -> (dyn A) + Send>() {}
fn where_pred<F>()
where
    F: Fn() -> (dyn A) + Send,
{
}
trait Super: Fn() -> (dyn A) + Send {}
fn assoc_bound<T: B<Item: Fn() -> (dyn A) + Send>>() {}

fn cast_types(x: &dyn A) {
    let _ = x as &(dyn A) + 1;
    let _ = x as &(dyn A);
    //~^ WARN unnecessary parentheses around type
}

fn main() {}
