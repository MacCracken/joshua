//! Serialization helpers shared by the modules.

use std::collections::{BTreeMap, HashMap};

use serde::{Serialize, Serializer};

/// Serialize a `HashMap` with its keys in order.
///
/// A `HashMap` iterates in a different order in every process. Written as it is, the
/// same state would give different bytes each time, so saved states could not be
/// compared or hashed.
pub(crate) fn sorted_map<K, V, S>(map: &HashMap<K, V>, serializer: S) -> Result<S::Ok, S::Error>
where
    K: Ord + Serialize,
    V: Serialize,
    S: Serializer,
{
    serializer.collect_map(map.iter().collect::<BTreeMap<_, _>>())
}
