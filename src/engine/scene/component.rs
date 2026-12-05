
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt::Debug;

/// Базовый интерфейс всех компонентов движка.
pub trait Component: Any + Debug + Send + Sync {
    fn as_any(&self) -> &dyn Any;

    fn as_any_mut(&mut self) -> &mut dyn Any;

    fn clone_box(&self) -> Box<dyn Component>;
}

/// Автоматическая реализация Component для подходящих типов.
impl<T> Component for T
where
    T: Any + Debug + Clone + Send + Sync,
{
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Component> {
        Box::new(self.clone())
    }
}

/// Клонирование компонентов, хранящихся в Box.
impl Clone for Box<dyn Component> {
    fn clone(&self) -> Self {
        self.as_ref().clone_box()
    }
}

/// Типизированное хранилище компонентов объекта.
#[derive(Default, Debug, Clone)]
pub struct ComponentStorage {
    components: HashMap<TypeId, Box<dyn Component>>,
}

impl ComponentStorage {
    pub fn new() -> Self {
        Self::default()
    }

    /// Добавляет компонент или заменяет существующий компонент того же типа.
    pub fn add<T: Component>(&mut self, component: T) {
        self.components.insert(
            TypeId::of::<T>(),
            Box::new(component),
        );
    }

    /// Получает компонент по типу.
    pub fn get<T: Component>(&self) -> Option<&T> {
        self.components
            .get(&TypeId::of::<T>())?
            .as_ref()
            .as_any()
            .downcast_ref::<T>()
    }

    /// Получает изменяемую ссылку на компонент.
    pub fn get_mut<T: Component>(&mut self) -> Option<&mut T> {
        self.components
            .get_mut(&TypeId::of::<T>())?
            .as_mut()
            .as_any_mut()
            .downcast_mut::<T>()
    }

    /// Удаляет компонент указанного типа.
    pub fn remove<T: Component>(&mut self) -> bool {
        self.components
            .remove(&TypeId::of::<T>())
            .is_some()
    }

    /// Проверяет наличие компонента.
    pub fn has<T: Component>(&self) -> bool {
        self.components.contains_key(&TypeId::of::<T>())
    }

    /// Возвращает количество компонентов.
    pub fn count(&self) -> usize {
        self.components.len()
    }
}
