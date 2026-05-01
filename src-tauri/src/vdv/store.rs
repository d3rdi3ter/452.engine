use std::sync::Arc;
use parking_lot::RwLock;
use once_cell::sync::Lazy;
use crate::vdv::model::VdvDataset;

/// Global in-memory store for the VDV dataset.
/// Using RwLock for concurrent access: multiple readers or one writer.
pub static DATASET: Lazy<Arc<RwLock<VdvDataset>>> = Lazy::new(|| {
    Arc::new(RwLock::new(VdvDataset::new("de")))
});

/// Helper function to get a read lock on the dataset.
pub fn get_dataset_read() -> parking_lot::RwLockReadGuard<'static, VdvDataset> {
    DATASET.read()
}

/// Helper function to get a write lock on the dataset.
pub fn get_dataset_write() -> parking_lot::RwLockWriteGuard<'static, VdvDataset> {
    DATASET.write()
}
