#[cfg(not(target_os = "twizzler"))]
use std::io::Result;

use std::{
    ffi::CString, io::{ErrorKind, Read, Seek, SeekFrom, Write}, ptr::NonNull, sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Condvar, Mutex, MutexGuard,
    },
    mem::MaybeUninit
};

use famfs_rs::meta::{famfs_superblock, famfs_log, FAMFS_SUPERBLOCK_SIZE, FAMFS_LOG_LEN, FAMFS_ALLOC_UNIT};

use crate::{
    ino_to_objid, objid_to_ino, DevicePage, ExternalFile, ExternalKind, ObjID, PagedDevice,
    PagedObjectStore, PosIo, PAGE_SIZE,
};
#[cfg(target_os = "twizzler")]
use twizzler::Result;

pub trait Device: PosIo + PagedDevice + Sync + Send {}

static BDEV_ID: AtomicU64 = AtomicU64::new(0);

const LOGICAL_BSIZE: u32 = 512;
const PHYSICAL_BSIZE: u32 = 512;
// In the backing file within qemu which this is abstracted over the famfs superblock lies at this offset. 
// I can't explain why this is the case. However in the real famfs store which would use CXL memory, this would lie in some 
// known physical address that would essentially just be memory. However currently the interface behaves 
// more like a file 
const ARBITRARY_OFFSET: u64 = 134217728; 

const REAL_SUPERBLOCK_OFFSET: u64 = ARBITRARY_OFFSET;
const REAL_LOG_OFFSET: u64 = FAMFS_SUPERBLOCK_SIZE + REAL_SUPERBLOCK_OFFSET;
const REAL_FILE_STORAGE_OFFSET: u64 = FAMFS_LOG_LEN + REAL_LOG_OFFSET;

struct CommitablePtr<T> {
    device: Arc<dyn Device>,
    offset: usize,
    backing: NonNull<T>
}

struct FamfsFile {
    device: Arc<dyn Device>,
    offset: usize,
    len: usize,
    cur: usize,
}

#[repr(align(2097152))]
struct SuperblockRegion([u8; FAMFS_SUPERBLOCK_SIZE as usize]);

#[repr(align(2097152))]
struct LogRegion([u8; FAMFS_LOG_LEN as usize]);

// We need to allocate a region for memory
struct FamfsMetadata {
    superblock: Box<MaybeUninit<SuperblockRegion>>,
    log: Box<MaybeUninit<LogRegion>>
}

impl FamfsMetadata {
    // This assumes that the metadata was initialized
    unsafe fn superblock(&mut self) -> &mut famfs_superblock {
        self.superblock.as_mut_ptr().cast::<famfs_superblock>().as_mut().unwrap()
    }

    unsafe fn log(&mut self) -> &mut famfs_log {
        self.log.as_mut_ptr().cast::<famfs_log>().as_mut().unwrap()
    }
}

pub struct FamfsStore {
    device: Arc<dyn Device>,
    lock: Mutex<()>,
    metadata: FamfsMetadata
}

impl FamfsStore {
    pub fn new<D: Device + 'static>(device: D) -> Result<Self> {
        let mut metadata = FamfsMetadata {
            superblock: Box::new(MaybeUninit::uninit()),
            log: Box::new(MaybeUninit::uninit()),
        };

        device.read(REAL_SUPERBLOCK_OFFSET, unsafe {
            std::slice::from_raw_parts_mut(metadata.superblock.as_mut_ptr().cast(), FAMFS_SUPERBLOCK_SIZE as usize)
        });

        device.read(REAL_LOG_OFFSET, unsafe {
            std::slice::from_raw_parts_mut(metadata.superblock.as_mut_ptr().cast(), FAMFS_LOG_LEN as usize)
        });

        let superblock = unsafe {
            metadata.superblock()
        };

        println!("superblock good: {}?", superblock.check_superblock());

        Ok(Self {
            device: Arc::new(device),
            lock: Mutex::default(),
            metadata: metadata,
        })
    }
}

impl PagedObjectStore for FamfsStore {
    fn create_object(&self, id: ObjID) -> Result<()> {
        todo!()
    }

    fn delete_object(&self, id: ObjID) -> Result<()> {
        todo!()
    }

    fn len(&self, id: ObjID) -> Result<u64> {
        todo!()
    }

    fn read_object(&self, id: ObjID, offset: u64, buf: &mut [u8]) -> Result<usize> {
        todo!()
    }

    fn write_object(&self, id: ObjID, offset: u64, buf: &[u8]) -> Result<()> {
        todo!()
    }

    fn page_in_object<'a>(&self, id: ObjID, reqs: &'a mut [crate::PageRequest]) -> Result<usize> {
        todo!()
    }

    fn page_out_object<'a>(&self, id: ObjID, reqs: &'a mut [crate::PageRequest]) -> Result<usize> {
        todo!()
    }
}