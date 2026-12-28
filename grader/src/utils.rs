use std::{
    fmt::{Debug, Display},
    io::{ErrorKind as IoErrorKind, Read, Result as IoResult},
    panic::panic_any,
    sync::mpsc::channel,
    thread,
};

use derive_more::{Display, Error};
use rayon::iter::ParallelIterator;

#[derive(Debug, Display, Error)]
#[display("{_0}")]
pub struct SimpleError(#[error(ignore)] pub String);

pub fn read_unless_eof<R: Read>(reader: &mut R, buf: &mut [u8]) -> IoResult<usize> {
    if buf.is_empty() {
        return Ok(0);
    }
    let buf_size = buf.len();
    let mut read_progress = 0usize;
    while read_progress < buf_size {
        match reader.read(buf) {
            // read returns 0 when at EOF or buf.is_empty()
            // since !buf.is_empty() is asserted through the guard statement
            // we can safely say that the reader is at EOF if Ok(0).
            Ok(0) => break,
            Ok(this_read) => {
                read_progress += this_read;
            }
            Err(e) => {
                if e.kind() != IoErrorKind::Interrupted {
                    return Err(e);
                }
            }
        }
    }
    Ok(read_progress)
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
