//! The sorts that hold the tables of the labelling.

use serde::{Serialize, de::DeserializeOwned};
use sort_governor::{SortSession, SortSpec, SorterHandle};

use crate::WriteError;

/// A sort of about `rows` rows of `row_bytes`, which keeps duplicates.
pub(super) async fn session<K, V>(
    sorter: &SorterHandle,
    rows: u64,
    row_bytes: u64,
    label: &'static str,
) -> Result<SortSession<K, V>, WriteError>
where
    K: Ord + Clone + Serialize + DeserializeOwned + Send + 'static,
    V: Serialize + DeserializeOwned + Send + 'static,
{
    let spec = SortSpec::new(rows, rows.saturating_mul(row_bytes)).labelled(label);
    Ok(sorter.submit(spec).await?.into_session(false))
}
