use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

// Heap-allocated, thread-safe, type-erased service instance owned by the container.
type OwnedService = Box<dyn Any + Send + Sync>;

// `TypeId` is already a compiler-generated hash, so an identity hasher skips SipHash overhead.
#[derive(Default)]
struct TypeIdHasher
{
    state: u64,
}

impl Hasher for TypeIdHasher
{
    fn finish(&self) -> u64
    {
        return self.state;
    }

    fn write(&mut self, bytes: &[u8])
    {
        let mut offset: usize = 0;
        while offset + 8 <= bytes.len()
        {
            let chunk = u64::from_ne_bytes([
                bytes[offset],
                bytes[offset + 1],
                bytes[offset + 2],
                bytes[offset + 3],
                bytes[offset + 4],
                bytes[offset + 5],
                bytes[offset + 6],
                bytes[offset + 7],
            ]);
            self.state ^= chunk;
            offset += 8;
        }
        while offset < bytes.len()
        {
            self.state = self.state.rotate_left(8) ^ u64::from(bytes[offset]);
            offset += 1;
        }
    }

    fn write_u64(&mut self, value: u64)
    {
        self.state ^= value;
    }

    fn write_u128(&mut self, value: u128)
    {
        self.state ^= (value as u64) ^ ((value >> 64) as u64);
    }
}

type ServiceMap = HashMap<TypeId, OwnedService, BuildHasherDefault<TypeIdHasher>>;

/// The app's internal state: one value per type, like a service collection.
pub struct Services
{
    entries: ServiceMap,
}

impl Services
{
    pub fn new() -> Services
    {
        return Services {
            entries: HashMap::with_hasher(BuildHasherDefault::default()),
        };
    }

    pub fn add<Service>(&mut self, service: Service)
    where
        Service: Send + Sync + 'static,
    {
        self.entries
            .insert(TypeId::of::<Service>(), Box::new(service));
    }

    pub fn get<Service>(&self) -> Option<&Service>
    where
        Service: 'static,
    {
        let entry = self.entries.get(&TypeId::of::<Service>())?;
        return entry.downcast_ref::<Service>();
    }
}

impl Default for Services
{
    fn default() -> Services
    {
        return Services::new();
    }
}
