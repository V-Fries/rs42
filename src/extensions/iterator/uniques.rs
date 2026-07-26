use std::collections::HashSet;
use std::hash::Hash;

/// Creates an iterator that yields unique elements from the original iterator in the order they
/// are first encountered
pub trait Uniques
where
    Self: Iterator + Sized,
    Self::Item: Eq + Hash + Clone,
{
    /// Creates an iterator that yields unique elements from the original iterator in the order
    /// they are first encountered
    ///
    /// Example
    /// ```
    /// use rs42::extensions::iterator::uniques::Uniques;
    ///
    ///
    /// match [0, 0, 1, 1, 2, 2]
    ///     .into_iter()
    ///     .uniques()
    ///     .collect::<Vec<_>>()
    ///     .as_slice()
    /// {
    ///     &[0, 1, 2] => println!("Ok"),
    ///     _ => panic!(),
    /// }
    ///
    /// match [2, 2, 0, 0, 1, 1, 3, 1, 2]
    ///     .into_iter()
    ///     .uniques()
    ///     .filter(|elem| *elem != 1)
    ///     .collect::<Vec<_>>()
    ///     .as_slice()
    /// {
    ///     &[2, 0, 3] => println!("Ok"),
    ///     _ => panic!(),
    /// }
    /// ```
    fn uniques(self) -> UniquesIterator<Self>;
}

impl<I> Uniques for I
where
    I: Iterator,
    I::Item: Eq + Hash + Clone,
{
    fn uniques(self) -> UniquesIterator<Self> {
        UniquesIterator {
            iter: self,
            seen: HashSet::new(),
        }
    }
}

/// Iterator that yields unique elements from the original iterator in the order they are first
/// encountered
///
/// Created by the `uniques` method on [`Iterator`] using the [`Uniques`] trait.
pub struct UniquesIterator<I: Iterator> {
    iter: I,
    seen: HashSet<I::Item>,
}

impl<I> Iterator for UniquesIterator<I>
where
    I: Iterator,
    I::Item: Eq + Hash + Clone,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter
            .by_ref()
            .find(|item| self.seen.insert(item.clone()))
    }
}
