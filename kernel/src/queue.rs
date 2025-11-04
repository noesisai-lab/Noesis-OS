pub use noesis_common::queue::*;

const SELFTEST_SLOTS: usize = 256;
const SELFTEST_MSG_SIZE: usize = 16;
const SELFTEST_MSGS: usize = 100_000;

static STORAGE: QueueStorage<{ SELFTEST_SLOTS * SELFTEST_MSG_SIZE }> = QueueStorage::new();
static QUEUE: SpscQueue<'static> = SpscQueue::from_storage(&STORAGE, SELFTEST_SLOTS, SELFTEST_MSG_SIZE);

pub fn boot_selftest() -> bool {
    let (producer, consumer) = QUEUE.split();
    let mut checksum: u64 = 0;
    for i in 0..SELFTEST_MSGS {
        // Enqueue message with monotonically increasing payload.
        producer
            .try_enqueue(|slot| {
                slot.fill(0);
                slot[..8].copy_from_slice(&(i as u64).to_le_bytes());
            })
            .expect("queue full during selftest");
        trace::inc_queue_enq();

        consumer
            .try_dequeue(|slot| {
                let mut arr = [0u8; 8];
                arr.copy_from_slice(&slot[..8]);
                checksum = checksum.wrapping_add(u64::from_le_bytes(arr));
            })
            .expect("queue empty during selftest");
        trace::inc_queue_deq();
    }

    crate::uart::puts("[Noesis-OS] QUEUE_SELFTEST checksum: ");
    crate::uart::put_u64(checksum);
    crate::uart::puts("\n");

    let expected: u64 = (((SELFTEST_MSGS as u128 - 1) * (SELFTEST_MSGS as u128)) / 2) as u64;
    if checksum == expected {
        crate::uart::puts("[Noesis-OS] QUEUE_SELFTEST PASS\n");
        true
    } else {
        crate::uart::puts("[Noesis-OS] QUEUE_SELFTEST FAIL\n");
        false
    }
}
use crate::trace;
