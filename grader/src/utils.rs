use std::{
    fmt::{Debug, Display},
    panic::panic_any,
    sync::mpsc::channel,
    thread,
};

use derive_more::{Display, Error};
use rayon::iter::ParallelIterator;

use crate::SmartStringEager;

#[derive(Debug, Display, Error)]
#[display("{_0}")]
pub struct SimpleError(#[error(ignore)] pub String);

pub trait StrFormatHelper {
    fn clone_indented(&self, level: usize) -> String;
}
impl StrFormatHelper for str {
    fn clone_indented(&self, level: usize) -> String {
        // Precomputing ident_prefix here does not cause an allocation unless level > 24.
        // Should that happen, someone clearly went insane anyway so it doesn't really matter.
        let mut indent_prefix = SmartStringEager::new();
        for _ in 0..level {
            indent_prefix.push(' ');
        }
        let mut out = String::with_capacity(self.len());
        for line in self.split_inclusive('\n') {
            out.push_str(&indent_prefix);
            out.push_str(line);
        }
        out
    }
}

pub struct JoinFormatted<'a, I, J>(&'a I, J)
where
    I: ?Sized;
impl<'a, I, J> Debug for JoinFormatted<'a, I, J>
where
    &'a I: IntoIterator,
    <&'a I as IntoIterator>::Item: Debug,
    J: Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut iter = self.0.into_iter().peekable();
        while let Some(item) = iter.next() {
            item.fmt(f)?;
            if iter.peek().is_some() {
                self.1.fmt(f)?;
            }
        }
        Ok(())
    }
}
impl<'a, I, J> Display for JoinFormatted<'a, I, J>
where
    &'a I: IntoIterator,
    <&'a I as IntoIterator>::Item: Display,
    J: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut iter = self.0.into_iter().peekable();
        while let Some(item) = iter.next() {
            item.fmt(f)?;
            if iter.peek().is_some() {
                self.1.fmt(f)?;
            }
        }
        Ok(())
    }
}

pub trait IteratorExtension: Iterator {
    fn join_formatted<J>(&self, joiner: J) -> JoinFormatted<'_, Self, J> {
        JoinFormatted(self, joiner)
    }
}
impl<T> IteratorExtension for T where T: Iterator {}

pub trait ParallelIteratorExtension: ParallelIterator {
    fn for_each_linear<F>(self, fun: F)
    where
        F: FnMut(Self::Item) + Send + 'static;
}

impl<T> ParallelIteratorExtension for T
where
    T: ParallelIterator,
    T::Item: 'static,
{
    fn for_each_linear<F>(self, mut fun: F)
    where
        F: FnMut(Self::Item) + Send + 'static,
    {
        let (sender, receiver) = channel();
        let handle = thread::spawn(move || {
            for x in receiver {
                fun(x)
            }
        });
        self.for_each(|x| {
            sender
                .send(x)
                .expect("Consumer thread should live at least as long as the iterator")
        });
        drop(sender);
        handle.join().map_err(panic_any);
    }
}
