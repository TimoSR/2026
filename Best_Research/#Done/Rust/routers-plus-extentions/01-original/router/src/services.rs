use std::any::{Any, TypeId};
use std::collections::HashMap;

// Heap-allocated, type-erased service instance owned by the container.
type OwnedService = Box<dyn Any>;

/// The app's internal state: one value per type, like a service collection.
pub struct Services
{
    entries: HashMap<TypeId, OwnedService>,
}

impl Services
{
    pub fn new() -> Services
    {
        return Services {
            entries: HashMap::new(),
        };
    }

    pub fn add<Service>(&mut self, service: Service)
    where
        Service: 'static,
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
