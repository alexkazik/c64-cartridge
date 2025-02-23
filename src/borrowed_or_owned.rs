use core::borrow::Borrow;
use core::ops::Deref;

pub(crate) enum BorrowedOrOwned<'a, B, O = B> {
    Borrowed(&'a B),
    Owned(O),
}

impl<B, O> Borrow<B> for BorrowedOrOwned<'_, B, O>
where
    O: Borrow<B>,
{
    #[inline]
    fn borrow(&self) -> &B {
        match self {
            BorrowedOrOwned::Borrowed(b) => b,
            BorrowedOrOwned::Owned(o) => o.borrow(),
        }
    }
}

impl<B, O> Deref for BorrowedOrOwned<'_, B, O>
where
    O: Borrow<B>,
{
    type Target = B;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.borrow()
    }
}

impl<B, O> AsRef<B> for BorrowedOrOwned<'_, B, O>
where
    O: Borrow<B>,
{
    #[inline]
    fn as_ref(&self) -> &B {
        self.borrow()
    }
}
