//! Explicit, operation-local resource accounting for parsers.
//!
//! Counters measure only instrumented work, not process RSS, allocator overhead
//! or elapsed time. Existing parser limits remain authoritative until callers
//! are migrated. A single budget must be passed through nested operations to
//! make their consumption cumulative.

/// A cumulative resource charged before the corresponding work is performed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    ReadBytes,
    AllocationBytes,
    Nodes,
    ExpandedBytes,
    WorkUnits,
}

/// Totals for one analysis operation. Allocation bytes represent cumulative
/// requested reservations, not live memory, and are not refunded on release.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResourceAmounts {
    pub read_bytes: u64,
    pub allocation_bytes: u64,
    pub nodes: u64,
    pub expanded_bytes: u64,
    pub work_units: u64,
}

impl ResourceAmounts {
    pub fn get(&self, kind: ResourceKind) -> u64 {
        match kind {
            ResourceKind::ReadBytes => self.read_bytes,
            ResourceKind::AllocationBytes => self.allocation_bytes,
            ResourceKind::Nodes => self.nodes,
            ResourceKind::ExpandedBytes => self.expanded_bytes,
            ResourceKind::WorkUnits => self.work_units,
        }
    }

    fn get_mut(&mut self, kind: ResourceKind) -> &mut u64 {
        match kind {
            ResourceKind::ReadBytes => &mut self.read_bytes,
            ResourceKind::AllocationBytes => &mut self.allocation_bytes,
            ResourceKind::Nodes => &mut self.nodes,
            ResourceKind::ExpandedBytes => &mut self.expanded_bytes,
            ResourceKind::WorkUnits => &mut self.work_units,
        }
    }
}

/// Explicit ceilings supplied by the caller. No implicit unlimited policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceLimits {
    pub totals: ResourceAmounts,
    /// Absolute nesting depth; the root is at depth zero.
    pub max_depth: u32,
}

/// A tool limitation, not evidence of damage to the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetError {
    Exhausted {
        kind: ResourceKind,
        requested: u64,
        remaining: u64,
    },
    DepthExceeded {
        requested: u32,
        limit: u32,
    },
    Cancelled,
}

/// Shared, synchronous accounting state for a single analysis operation.
///
/// Pass by mutable reference to child operations, rather than constructing
/// fresh budgets that would reset cumulative limits. Cancellation is local
/// and cooperative: worker signalling and asynchronous polling belong to
/// the callers that integrate this type.
#[derive(Debug)]
pub struct ResourceBudget {
    limits: ResourceLimits,
    used: ResourceAmounts,
    peak_depth: u32,
    cancelled: bool,
}

impl ResourceBudget {
    pub fn new(limits: ResourceLimits) -> Self {
        Self {
            limits,
            used: ResourceAmounts::default(),
            peak_depth: 0,
            cancelled: false,
        }
    }

    pub fn limits(&self) -> ResourceLimits {
        self.limits
    }

    pub fn used(&self) -> ResourceAmounts {
        self.used
    }

    pub fn peak_depth(&self) -> u32 {
        self.peak_depth
    }

    pub fn remaining(&self, kind: ResourceKind) -> u64 {
        // Every successful charge is checked against the remaining amount.
        self.limits.totals.get(kind) - self.used.get(kind)
    }

    /// Make cancellation sticky for this operation.
    pub fn cancel(&mut self) {
        self.cancelled = true;
    }

    pub fn checkpoint(&self) -> Result<(), BudgetError> {
        if self.cancelled {
            Err(BudgetError::Cancelled)
        } else {
            Ok(())
        }
    }

    /// Check admission without changing the accounting state.
    pub fn check(&self, kind: ResourceKind, amount: u64) -> Result<(), BudgetError> {
        self.checkpoint()?;
        let remaining = self.remaining(kind);
        if amount > remaining {
            return Err(BudgetError::Exhausted {
                kind,
                requested: amount,
                remaining,
            });
        }
        Ok(())
    }

    /// Charge before performing work. Failed charges leave all totals intact.
    /// Work admitted here remains charged even if the caller later fails.
    pub fn charge(&mut self, kind: ResourceKind, amount: u64) -> Result<(), BudgetError> {
        self.check(kind, amount)?;
        // The remaining-amount check also prevents u64 overflow.
        *self.used.get_mut(kind) += amount;
        Ok(())
    }

    /// Admit an absolute depth and record the deepest admitted operation.
    /// Siblings reuse the same depth; their cumulative charges still add up.
    /// Callers must derive child depth with checked arithmetic.
    pub fn check_depth(&mut self, depth: u32) -> Result<(), BudgetError> {
        self.checkpoint()?;
        if depth > self.limits.max_depth {
            return Err(BudgetError::DepthExceeded {
                requested: depth,
                limit: self.limits.max_depth,
            });
        }
        self.peak_depth = self.peak_depth.max(depth);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [ResourceKind; 5] = [
        ResourceKind::ReadBytes,
        ResourceKind::AllocationBytes,
        ResourceKind::Nodes,
        ResourceKind::ExpandedBytes,
        ResourceKind::WorkUnits,
    ];

    fn budget(limit: u64, max_depth: u32) -> ResourceBudget {
        ResourceBudget::new(ResourceLimits {
            totals: ResourceAmounts {
                read_bytes: limit,
                allocation_bytes: limit,
                nodes: limit,
                expanded_bytes: limit,
                work_units: limit,
            },
            max_depth,
        })
    }

    #[test]
    fn each_counter_is_independent_and_accepts_exact_limit() {
        for kind in KINDS {
            let mut b = budget(10, 2);
            assert_eq!(b.check(kind, 10), Ok(()));
            assert_eq!(b.used(), ResourceAmounts::default());
            assert_eq!(b.charge(kind, 10), Ok(()));
            assert_eq!(b.charge(kind, 0), Ok(()));
            for other in KINDS {
                assert_eq!(b.used().get(other), if other == kind { 10 } else { 0 });
            }
            let before = b.used();
            assert_eq!(
                b.charge(kind, 1),
                Err(BudgetError::Exhausted {
                    kind,
                    requested: 1,
                    remaining: 0,
                })
            );
            assert_eq!(b.used(), before);
        }
    }

    #[test]
    fn maximum_counter_cannot_wrap() {
        let mut b = budget(u64::MAX, 0);
        let kind = ResourceKind::ExpandedBytes;
        b.charge(kind, u64::MAX - 1).unwrap();
        assert_eq!(
            b.charge(kind, 2),
            Err(BudgetError::Exhausted {
                kind,
                requested: 2,
                remaining: 1,
            })
        );
        b.charge(kind, 1).unwrap();
        assert_eq!(b.used().get(kind), u64::MAX);
        assert!(b.charge(kind, 1).is_err());
    }

    #[test]
    fn zero_budget_admits_only_zero() {
        let mut b = budget(0, 0);
        for kind in KINDS {
            assert_eq!(b.charge(kind, 0), Ok(()));
            assert!(b.charge(kind, 1).is_err());
        }
        assert_eq!(b.check_depth(0), Ok(()));
        assert!(b.check_depth(1).is_err());
    }

    #[test]
    fn siblings_share_cumulative_budget_and_depth_is_not_additive() {
        fn child(b: &mut ResourceBudget, depth: u32) -> Result<(), BudgetError> {
            b.check_depth(depth)?;
            b.charge(ResourceKind::ExpandedBytes, 4)
        }

        let mut b = budget(10, 2);
        child(&mut b, 1).unwrap();
        child(&mut b, 2).unwrap();
        assert_eq!(b.peak_depth(), 2);
        assert!(matches!(
            child(&mut b, 1),
            Err(BudgetError::Exhausted { remaining: 2, .. })
        ));
        assert_eq!(
            child(&mut b, 3),
            Err(BudgetError::DepthExceeded {
                requested: 3,
                limit: 2,
            })
        );
        assert_eq!(b.used().expanded_bytes, 8);
        assert_eq!(b.peak_depth(), 2);
    }

    #[test]
    fn cancellation_preserves_prior_accounting_and_blocks_all_admission() {
        let mut b = budget(10, 2);
        b.charge(ResourceKind::Nodes, 3).unwrap();
        b.check_depth(1).unwrap();
        let before = b.used();
        b.cancel();
        b.cancel();
        assert_eq!(b.checkpoint(), Err(BudgetError::Cancelled));
        for kind in KINDS {
            assert_eq!(b.check(kind, 0), Err(BudgetError::Cancelled));
            assert_eq!(b.charge(kind, 0), Err(BudgetError::Cancelled));
        }
        assert_eq!(b.check_depth(2), Err(BudgetError::Cancelled));
        assert_eq!(b.used(), before);
        assert_eq!(b.peak_depth(), 1);
    }
}
