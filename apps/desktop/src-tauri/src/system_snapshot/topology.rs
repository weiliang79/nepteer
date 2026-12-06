//! Normalized CPU03 records. Lengths are synthetic framing units, NEVER Win32 ABI bytes.
//! W2 must validate native layout/alignment/bounds before constructing this representation.
use super::Failure;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Processor {
    pub group: u16,
    pub index: u8,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mask {
    pub group: u16,
    pub bits: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Relationship {
    Group(Mask),
    Core { id: u32, masks: Vec<Mask> },
    Package { id: u32, masks: Vec<Mask> },
    Unknown(u32),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub length: usize,
    pub relationship: Relationship,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopologyInput {
    pub extent: usize,
    pub records: Vec<Record>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Membership {
    pub id: u32,
    pub processors: Vec<Processor>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Topology {
    pub groups: Vec<u16>,
    pub cores: Vec<Membership>,
    pub packages: Vec<Membership>,
    pub logical_processors: u32,
}
fn members(masks: &[Mask]) -> Result<BTreeSet<Processor>, Failure> {
    let mut result = BTreeSet::new();
    let mut groups = BTreeSet::new();
    if masks.is_empty() {
        return Err(Failure::Coverage);
    }
    for mask in masks {
        if mask.bits == 0 {
            return Err(Failure::Bounds);
        }
        if !groups.insert(mask.group) {
            return Err(Failure::Duplicate);
        }
        for index in 0..64 {
            if mask.bits & (1u64 << index) != 0 {
                result.insert(Processor {
                    group: mask.group,
                    index,
                });
            }
        }
    }
    Ok(result)
}
impl TopologyInput {
    pub fn validate(self) -> Result<Topology, Failure> {
        let mut offset = 0usize;
        let mut groups = BTreeMap::new();
        let mut cores = BTreeMap::new();
        let mut packages = BTreeMap::new();
        for record in self.records {
            // Synthetic framing: one header unit plus one unit per normalized mask.
            let mask_count = match &record.relationship {
                Relationship::Group(_) => 1,
                Relationship::Core { masks, .. } | Relationship::Package { masks, .. } => {
                    masks.len()
                }
                Relationship::Unknown(_) => 0,
            };
            let minimum = 1usize.checked_add(mask_count).ok_or(Failure::Overflow)?;
            if record.length < minimum {
                return Err(Failure::Record);
            }
            offset = offset.checked_add(record.length).ok_or(Failure::Overflow)?;
            if offset > self.extent {
                return Err(Failure::Record);
            }
            match record.relationship {
                Relationship::Group(mask) => {
                    let id = mask.group;
                    if groups.insert(id, members(&[mask])?).is_some() {
                        return Err(Failure::Duplicate);
                    }
                }
                Relationship::Core { id, masks } => {
                    if cores.insert(id, members(&masks)?).is_some() {
                        return Err(Failure::Duplicate);
                    }
                }
                Relationship::Package { id, masks } => {
                    if packages.insert(id, members(&masks)?).is_some() {
                        return Err(Failure::Duplicate);
                    }
                }
                Relationship::Unknown(_) => (), // Safely framed unknowns never contribute counts.
            }
        }
        if offset != self.extent || groups.is_empty() || cores.is_empty() || packages.is_empty() {
            return Err(Failure::Coverage);
        }
        let logical: BTreeSet<_> = groups.values().flatten().copied().collect();
        let partition = |relations: &BTreeMap<u32, BTreeSet<Processor>>| -> Result<(), Failure> {
            let mut seen = BTreeSet::new();
            for set in relations.values() {
                for processor in set {
                    if !seen.insert(*processor) {
                        return Err(Failure::Duplicate);
                    }
                }
            }
            if seen != logical {
                return Err(Failure::Coverage);
            }
            Ok(())
        };
        partition(&cores)?;
        partition(&packages)?;
        // Every core must belong wholly to exactly one package, independent of group count.
        if cores
            .values()
            .any(|core| !packages.values().any(|package| core.is_subset(package)))
        {
            return Err(Failure::Coverage);
        }
        let logical_processors = u32::try_from(logical.len()).map_err(|_| Failure::Overflow)?;
        u32::try_from(cores.len()).map_err(|_| Failure::Overflow)?;
        u32::try_from(packages.len()).map_err(|_| Failure::Overflow)?;
        let membership = |map: BTreeMap<u32, BTreeSet<Processor>>| {
            map.into_iter()
                .map(|(id, processors)| Membership {
                    id,
                    processors: processors.into_iter().collect(),
                })
                .collect()
        };
        Ok(Topology {
            groups: groups.into_keys().collect(),
            cores: membership(cores),
            packages: membership(packages),
            logical_processors,
        })
    }
}
