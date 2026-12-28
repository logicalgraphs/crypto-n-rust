pub trait Monoid {
   fn mempty() -> Self;
   fn mappend(&self, b: &Self) -> Self;
}

pub fn mconcat<M: Monoid>(m: &[M]) -> M {
   fn mappendf<M: Monoid>(a: M, b: &M) -> M { a.mappend(b) }
   m.iter().fold(M::mempty(),  mappendf)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Any { val: bool }

impl From<bool> for Any {
   fn from(b: bool) -> Self { Self { val: b } }
}

impl Monoid for Any {
   fn mempty() -> Self { Any { val: false } }
   fn mappend(&self, b: &Self) -> Self { Any { val: self.val || b.val } }
}

// ----- TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod tests {
   use super::*;

   #[test] fn test_mconcat_any_false() {
      let all_false = vec![false, false, false, false];
      let any_falses: Vec<Any> = all_false.into_iter().map(Any::from).collect();
      let expected = Any { val: false };
      assert_eq!(expected, mconcat(&any_falses));
   }

   #[test] fn test_mconcat_any_true() {
      let one_true = vec![false, false, true, false];
      let any_true: Vec<Any> = one_true.into_iter().map(Any::from).collect();
      let expected = Any { val: true };
      assert_eq!(expected, mconcat(&any_true));
   }
}
