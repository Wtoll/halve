#![no_std]
#![allow(incomplete_features)]
#![feature(generic_const_exprs)]
#![feature(ptr_cast_array)]
#![feature(transmute_prefix)]
#![feature(min_generic_const_args)]

pub trait Halve {
    type Half;

    fn halve(self) -> [Self::Half; 2];
}

impl<T, const N: usize> Halve for [T; N]
where
    [T; N]: sealed::HalvableArray
{
    type Half = <Self as sealed::HalvableArray>::Half;

    fn halve(self) -> [<Self as sealed::HalvableArray>::Half; 2] {
        sealed::HalvableArray::halve(self)
    }
}

impl<'a, T, const N: usize> Halve for &'a [T; N]
where
    [T; N]: sealed::HalvableArray
{
    type Half = &'a <[T; N] as sealed::HalvableArray>::Half;

    fn halve(self) -> [&'a <[T; N] as sealed::HalvableArray>::Half; 2] {
        let (a, b) = sealed::HalvableArray::halve_ref(self);
        [a, b]
    }
}

impl<'a, T, const N: usize> Halve for &'a mut [T; N]
where
    [T; N]: sealed::HalvableArray
{
    type Half = &'a mut <[T; N] as sealed::HalvableArray>::Half;

    fn halve(self) -> [&'a mut <[T; N] as sealed::HalvableArray>::Half; 2] {
        let (a, b) = sealed::HalvableArray::halve_mut(self);
        [a, b]
    }
}

mod sealed {
    struct Assert<const B: bool>;
    trait IsTrue {}
    impl IsTrue for Assert<true> {}

    pub unsafe trait HalvableArray {
        type Half;

        fn halve(self) -> [Self::Half; 2];

        fn halve_ref(&self) -> (&Self::Half, &Self::Half);

        fn halve_mut(&mut self) -> (&mut Self::Half, &mut Self::Half);
    }

    unsafe impl<T, const N: usize> HalvableArray for [T; N]
    where
        Assert<{ const { N % 2 == 0 } }>: IsTrue,
        [T; const { N / 2 }]:,
    {
        type Half = [T; const {N / 2}];

        fn halve(self) -> [Self::Half; 2] {
            unsafe { core::mem::transmute_prefix(self) }
        }

        fn halve_ref(&self) -> (&Self::Half, &Self::Half) {
            let (a, b) = self.split_at(N);
            (unsafe { &*a.as_ptr().cast_array() }, unsafe { &*b.as_ptr().cast_array() })
        }

        fn halve_mut(&mut self) -> (&mut Self::Half, &mut Self::Half) {
            let (a, b) = self.split_at_mut(N);
            (unsafe { &mut *a.as_mut_ptr().cast_array() }, unsafe { &mut *b.as_mut_ptr().cast_array() })
        }
    }
}
