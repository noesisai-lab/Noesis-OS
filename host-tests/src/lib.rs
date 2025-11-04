use noesis_common::time::ticks_to_ns;

pub fn sanity_check() -> bool {
    ticks_to_ns(1_000_000_000, 1_000_000_000) == 1_000_000_000
}

#[cfg(test)]
mod tests {
    use noesis_common::queue::{QueueError, QueueStorage, SpmcQueue, SpscQueue};
    use noesis_common::region::{RegionArena, RegionClass};
    use noesis_common::time::{ns_to_ticks, ticks_to_ns};
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn ticks_to_ns_monotonic(freq in 1u64..=1_000_000_000, ticks_a in 0u64..=1_000_000_000_000, ticks_b in 0u64..=1_000_000_000_000) {
            let ns_a = ticks_to_ns(ticks_a, freq);
            let ns_b = ticks_to_ns(ticks_b, freq);
            if ticks_a < ticks_b {
                prop_assert!(ns_a <= ns_b);
            } else if ticks_a > ticks_b {
                prop_assert!(ns_a >= ns_b);
            } else {
                prop_assert_eq!(ns_a, ns_b);
            }
        }
    }

    proptest! {
        #[test]
        fn roundtrip_ns(freq in 1u64..=1_000_000_000, ns in 0u64..=10_000_000_000_000) {
            let ticks = ns_to_ticks(ns, freq);
            let restored = ticks_to_ns(ticks, freq);

            let resolution = 1_000_000_000u64.saturating_div(freq).max(1);
            let tolerance = resolution + 1;
            let diff = restored.abs_diff(ns);
            prop_assert!(diff <= tolerance);
        }
    }

    #[test]
    fn spsc_queue_orders_messages() {
        static STORAGE: QueueStorage<{ 128 * 8 }> = QueueStorage::new();
        let queue = SpscQueue::from_storage(&STORAGE, 128, 8);
        let (producer, consumer) = queue.split();

        for value in 0u64..1_000 {
            producer
                .try_enqueue(|slot| slot.copy_from_slice(&value.to_le_bytes()))
                .unwrap();

            let mut out = [0u8; 8];
            consumer
                .try_dequeue(|slot| out.copy_from_slice(slot))
                .unwrap();
            assert_eq!(u64::from_le_bytes(out), value);
        }

        assert!(queue.is_empty());
        assert_eq!(queue.len(), 0);
        assert!(matches!(consumer.try_dequeue(|_| {}), Err(QueueError::Empty)));
    }

    #[test]
    fn spmc_queue_single_consumer_matches_spsc() {
        static STORAGE: QueueStorage<{ 64 * 8 }> = QueueStorage::new();
        let queue = SpmcQueue::from_storage(&STORAGE, 64, 8);
        let (producer, consumer) = queue.split();

        let mut seen = 0u64;
        for value in 0u64..128 {
            producer
                .try_enqueue(|slot| slot.copy_from_slice(&value.to_le_bytes()))
                .unwrap();

            consumer
                .try_dequeue(|slot| {
                    let mut tmp = [0u8; 8];
                    tmp.copy_from_slice(slot);
                    let val = u64::from_le_bytes(tmp);
                    assert_eq!(val, seen);
                    seen += 1;
                })
                .unwrap();
        }

        assert_eq!(queue.len(), 0);
    }

    #[test]
    fn region_arena_linear_allocation() {
        let mut backing = [0u8; 4096];
        let arena = RegionArena::new(backing.as_mut_ptr(), backing.len(), RegionClass::Ddr);
        let a = arena.alloc(256, 64).expect("alloc a");
        let b = arena.alloc(256, 64).expect("alloc b");
        assert!(a.ptr != b.ptr);
        assert!(b.ptr as usize >= a.ptr as usize + a.len);
    }
}
