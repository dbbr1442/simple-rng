use std::{ffi::c_void, fmt::Display, ops::{Add, Bound, RangeBounds, Sub}};

use libc::{O_RDONLY, close, open};
use num_traits::{Bounded, Euclid, One, PrimInt};

pub struct Rng {
    fd: i32,
}

#[derive(Clone, Copy)]
pub enum Mode {
    Urandom,
    Random
}

pub trait GetRandomNumber<T> {
    fn random_nuber(&mut self) -> Result<T, ()>;
}

pub trait GetRandomRange<T> {
    fn random_range(&mut self, range: impl RangeBounds<T>) -> Result<T, ()>;
}

impl Rng {
    pub fn new(mode: Mode) -> Result<Self, ()> {
        let path = match mode {
            Mode::Urandom => c"/dev/urandom",
            Mode::Random => c"/dev/random",
        };

        let fd = unsafe {
            let fd = open(path.as_ptr(), O_RDONLY);
            if fd == -1 {
                return Err(());
            }
            fd
        };

        Ok(Self { fd })
    } 
}

impl Drop for Rng {
    fn drop(&mut self) {
        unsafe {
            close(self.fd);
        }
    }
}

impl<T: PrimInt> GetRandomNumber<T> for Rng {
    fn random_nuber(&mut self) -> Result<T, ()> {
        let mut number = T::zero();
        
        unsafe {
            let res = libc::read(self.fd, &raw mut number as *mut c_void, size_of::<T>());
            if res == -1 {
                return Err(());
            }
        }
        
        Ok(number)
    }
}

impl<T> GetRandomRange<T> for Rng
where 
    Rng: GetRandomNumber<T>,
    T: Bounded + Add<Output = T> + Sub<Output = T> + Euclid + Copy + One + Display,
{
    fn random_range(&mut self, range: impl RangeBounds<T>) -> Result<T, ()> {
        let (lower, upper) = (
            match range.start_bound() {
                Bound::Unbounded => T::min_value(),
                Bound::Included(num) => *num,
                Bound::Excluded(num) => *num+T::one(),
            }, 
            match range.end_bound() {
                Bound::Unbounded => T::max_value(),
                Bound::Included(num) => *num+T::one(),
                Bound::Excluded(num) => *num,
            }
        );

        let number = self.random_nuber()?;

        Ok((number.rem_euclid(&(upper-lower))) + lower)
    }
} 
