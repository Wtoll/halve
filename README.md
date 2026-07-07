# Halve

Halve is a tiny crate that exposes an interface for referencing and operating over **exactly** half of a value.

## Usage

```rust
#![feature(generic_const_exprs)]

use halve::Halve;

fn main() {
    // Halve an array
    let a = [1, 2, 3, 4, 5, 6, 7, 8];
    let [left, right]: [[i32; 4]; 2] = a.halve();

    // The following, however, would not compile, as the array does not have an
    // even number of elements
    let a = [1, 2, 3, 4, 5, 6, 7];
    let [left, right] = a.halve();
    
    // Halve a shared reference to an array into two shared references, one for
    // each half of the array
    let a = &[1, 2, 3, 4, 5, 6, 7, 8];
    let [left, right]: [&[i32; 4]; 2] = a.halve();

    // Halve an exclusive reference to an array into two exclusive references,
    // one for each half of the array
    let a = &mut [1, 2, 3, 4, 5, 6, 7, 8];
    let [left, right]: [&mut [i32; 4]; 2] = a.halve();
}
```

## Requirements

This crate requires the use of nightly compiler features. It cannot be used on the stable channel. Additionally, you **must** include the `#![feature(generic_const_exprs)]` attribute at the top of your crate or you will experience some confusing compiler errors.

## Why

There are some operations that can be optimized based upon the knowledge that a value can be split exactly in half. Other operations can be recursively defined based on their ability for a value to be split exactly in half. Formalizing this property at the type level allows it to be used as a constraint for further optimizing such operations. Lastly, the ability for something to be split exactly in half can be a useful constraint for being able to ignore residuals.
