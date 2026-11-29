//! Shared metadata extraction context for a ZIP inspection.
//!
//! The legacy path keeps its current local ceilings. The opt-in path shares
//! one budget across all metadata readers, and stops admitting work after
//! the first typed budget failure.

use super::{BudgetedExtractError, ZipEntry, extract, extract_budgeted};
use crate::resource::{BudgetError, ResourceBudget};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};

pub(super) struct MetadataReader<'a> {
    budget: RefCell<Option<&'a mut ResourceBudget>>,
    failure: Cell<Option<BudgetError>>,
}

impl<'a> MetadataReader<'a> {
    pub(super) fn new(budget: Option<&'a mut ResourceBudget>) -> Self {
        Self {
            budget: RefCell::new(budget),
            failure: Cell::new(None),
        }
    }

    pub(super) fn is_budgeted(&self) -> bool {
        self.budget.borrow().is_some()
    }

    pub(super) fn finish(&self) -> Result<(), BudgetError> {
        self.failure.get().map_or(Ok(()), Err)
    }

    pub(super) fn allow_depth(&self, depth: u32) -> bool {
        if self.failure.get().is_some() {
            return false;
        }
        if let Some(budget) = self.budget.borrow_mut().as_deref_mut()
            && let Err(error) = budget.check_depth(depth)
        {
            self.failure.set(Some(error));
            return false;
        }
        true
    }

    pub(super) fn owned(&self, data: &[u8], entry: &ZipEntry, limit: u64) -> Option<Vec<u8>> {
        if self.failure.get().is_some() {
            return None;
        }
        let mut slot = self.budget.borrow_mut();
        match slot.as_deref_mut() {
            None => extract(data, entry, limit).ok(),
            Some(budget) => match extract_budgeted(data, entry, limit, budget) {
                Ok(bytes) => Some(bytes),
                Err(BudgetedExtractError::Budget(error)) => {
                    self.failure.set(Some(error));
                    None
                }
                Err(BudgetedExtractError::Extract(_)) => None,
            },
        }
    }

    pub(super) fn view<'data>(
        &self,
        data: &'data [u8],
        entry: &ZipEntry,
        limit: u64,
    ) -> Option<Cow<'data, [u8]>> {
        if self.budget.borrow().is_none() {
            return super::extract::extract_view(data, entry, limit).ok();
        }
        self.owned(data, entry, limit).map(Cow::Owned)
    }
}
