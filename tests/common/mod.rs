#![allow(dead_code)]

use std::ops::{Deref, DerefMut};
use std::sync::Arc;
use std::time::Duration;

pub use scratch_boring::{
    AssetServer, Assets, AudioPlayer, AudioSource, ButtonInput, ButtonState, ChildOf, Component,
    Entity, Image, KeyCode, KeyboardInput, MessageReader, MouseButton, PlaybackSettings, Quat,
    Resource, Sprite, Text2d, Time, Transform, Vec2, Vec3, Visibility, Volume, Window, World,
};

pub struct MinimalPlugins;
#[derive(Default)]
pub struct AssetPlugin;
#[derive(Default)]
pub struct ImagePlugin;
#[derive(Default)]
pub struct AudioPlugin;

#[derive(Clone, Copy)]
pub enum Schedule {
    Startup,
    Update,
}
pub use Schedule::{Startup, Update};

pub fn resource_key<T: 'static>() -> String {
    let full = std::any::type_name::<T>();
    if let Some(lt) = full.find('<') {
        let outer = full[..lt].rsplit("::").next().unwrap_or(&full[..lt]);
        let inner = &full[lt + 1..full.len() - 1];
        let inner_short = inner.rsplit("::").next().unwrap_or(inner);
        if outer == "ButtonInput" && inner_short == "KeyCode" {
            "ButtonInput".to_string()
        } else {
            format!("{outer}<{inner_short}>")
        }
    } else {
        full.rsplit("::").next().unwrap_or(full).to_string()
    }
}

pub fn component_key<T: 'static>() -> String {
    let full = std::any::type_name::<T>();
    if let Some(lt) = full.find('<') {
        let outer = full[..lt].rsplit("::").next().unwrap_or(&full[..lt]);
        outer.to_string()
    } else {
        full.rsplit("::").next().unwrap_or(full).to_string()
    }
}

pub trait IntoSystems {
    fn into_vec(self) -> Vec<Box<dyn FnMut(&mut World)>>;
    fn chain(self) -> Vec<Box<dyn FnMut(&mut World)>>
    where
        Self: Sized,
    {
        self.into_vec()
    }
}

impl<F: FnMut(&mut World) + 'static> IntoSystems for F {
    fn into_vec(self) -> Vec<Box<dyn FnMut(&mut World)>> {
        vec![Box::new(self)]
    }
}

impl IntoSystems for Vec<Box<dyn FnMut(&mut World)>> {
    fn into_vec(self) -> Vec<Box<dyn FnMut(&mut World)>> {
        self
    }
}

macro_rules! impl_into_systems_tuple {
    ($($T:ident),+) => {
        impl<$($T: IntoSystems),+> IntoSystems for ($($T,)+) {
            #[allow(non_snake_case)]
            fn into_vec(self) -> Vec<Box<dyn FnMut(&mut World)>> {
                let ($($T,)+) = self;
                let mut v = Vec::new();
                $(v.extend($T.into_vec());)+
                v
            }
        }
    };
}

impl_into_systems_tuple!(A);
impl_into_systems_tuple!(A, B);
impl_into_systems_tuple!(A, B, C);
impl_into_systems_tuple!(A, B, C, D);
impl_into_systems_tuple!(A, B, C, D, E);
impl_into_systems_tuple!(A, B, C, D, E, F);
impl_into_systems_tuple!(A, B, C, D, E, F, G);
impl_into_systems_tuple!(A, B, C, D, E, F, G, H);
impl_into_systems_tuple!(A, B, C, D, E, F, G, H, I);
impl_into_systems_tuple!(A, B, C, D, E, F, G, H, I, J);
impl_into_systems_tuple!(A, B, C, D, E, F, G, H, I, J, K);
impl_into_systems_tuple!(A, B, C, D, E, F, G, H, I, J, K, L);

pub struct TestApp {
    pub world: World,
    startup: Vec<Box<dyn FnMut(&mut World)>>,
    update: Vec<Box<dyn FnMut(&mut World)>>,
    startup_ran: bool,
}

pub type App = TestApp;

impl TestApp {
    pub fn new() -> Self {
        let mut world = World::new();
        world.insertResource(Arc::<str>::from("Time"), Arc::new(Time::new()) as Arc<dyn Resource>);
        world.insertResource(
            Arc::<str>::from("ButtonInput"),
            Arc::new(ButtonInput::<KeyCode>::new()) as Arc<dyn Resource>,
        );
        world.insertResource(
            Arc::<str>::from("ButtonInput<MouseButton>"),
            Arc::new(ButtonInput::<MouseButton>::new()) as Arc<dyn Resource>,
        );
        world.insertResource(
            Arc::<str>::from("MessageReader<KeyboardInput>"),
            Arc::new(MessageReader::<KeyboardInput>::new()) as Arc<dyn Resource>,
        );
        world.insertResource(
            Arc::<str>::from("Assets<Image>"),
            Arc::new(Assets::<Image>::default()) as Arc<dyn Resource>,
        );
        world.insertResource(
            Arc::<str>::from("AssetServer"),
            Arc::new(AssetServer::new()) as Arc<dyn Resource>,
        );
        Self {
            world,
            startup: Vec::new(),
            update: Vec::new(),
            startup_ran: false,
        }
    }

    pub fn add_plugins<T>(&mut self, _plugins: T) -> &mut Self {
        self
    }

    pub fn add_message<T>(&mut self) -> &mut Self {
        self
    }

    pub fn insert_resource<T: Resource + 'static>(&mut self, res: T) -> &mut Self {
        let key = resource_key::<T>();
        self.world
            .insertResource(Arc::<str>::from(key), Arc::new(res) as Arc<dyn Resource>);
        self
    }

    pub fn add_systems<S: IntoSystems>(&mut self, sched: Schedule, systems: S) -> &mut Self {
        match sched {
            Schedule::Startup => self.startup.extend(systems.into_vec()),
            Schedule::Update => self.update.extend(systems.into_vec()),
        }
        self
    }

    pub fn add_startup(&mut self, sys: fn(&mut World)) -> &mut Self {
        self.startup.push(Box::new(sys));
        self
    }

    pub fn add_update(&mut self, sys: fn(&mut World)) -> &mut Self {
        self.update.push(Box::new(sys));
        self
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    pub fn update(&mut self) {
        if !self.startup_ran {
            self.startup_ran = true;
            for sys in &mut self.startup {
                sys(&mut self.world);
            }
        }
        for sys in &mut self.update {
            sys(&mut self.world);
        }
        if let Some(res) = self.world.getResource(Arc::<str>::from("ButtonInput")) {
            if let Some(mut inp) = res.boring_as_any().downcast_ref::<ButtonInput<KeyCode>>().cloned() {
                inp.clearFrame();
                self.world
                    .insertResource(Arc::<str>::from("ButtonInput"), Arc::new(inp) as Arc<dyn Resource>);
            }
        }
        if let Some(res) = self.world.getResource(Arc::<str>::from("ButtonInput<MouseButton>")) {
            if let Some(mut inp) = res.boring_as_any().downcast_ref::<ButtonInput<MouseButton>>().cloned() {
                inp.clearFrame();
                self.world.insertResource(
                    Arc::<str>::from("ButtonInput<MouseButton>"),
                    Arc::new(inp) as Arc<dyn Resource>,
                );
            }
        }
        if let Some(res) = self.world.getResource(Arc::<str>::from("MessageReader<KeyboardInput>")) {
            if let Some(mut mr) = res
                .boring_as_any()
                .downcast_ref::<MessageReader<KeyboardInput>>()
                .cloned()
            {
                mr.events.clear();
                self.world.insertResource(
                    Arc::<str>::from("MessageReader<KeyboardInput>"),
                    Arc::new(mr) as Arc<dyn Resource>,
                );
            }
        }
        self.world.advanceTick();
    }

    pub fn resource<T: Resource + Clone + 'static>(&self) -> T {
        self.world.resource::<T>()
    }

    pub fn get_resource<T: Resource + Clone + 'static>(&self) -> Option<T> {
        self.world.get_resource::<T>()
    }

    pub fn with_resource_mut<T: Resource + Clone + 'static>(&mut self, f: impl FnOnce(&mut T)) {
        let mut guard = self.world.resource_mut::<T>();
        f(&mut guard);
    }

    pub fn press_key<T: std::fmt::Debug + Clone + Send + Sync + 'static>(&mut self, key: T) {
        self.with_resource_mut::<ButtonInput<T>>(|inp| {
            inp.pressKey(Arc::<str>::from(format!("{key:?}")));
        });
    }

    pub fn release_key<T: std::fmt::Debug + Clone + Send + Sync + 'static>(&mut self, key: T) {
        self.with_resource_mut::<ButtonInput<T>>(|inp| {
            inp.releaseKey(Arc::<str>::from(format!("{key:?}")));
        });
    }
}

pub struct ResGuard<'a, T: Resource + Clone + 'static> {
    world: &'a mut World,
    key: String,
    val: Option<T>,
}

impl<'a, T: Resource + Clone + 'static> Deref for ResGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.val.as_ref().unwrap()
    }
}

impl<'a, T: Resource + Clone + 'static> DerefMut for ResGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.val.as_mut().unwrap()
    }
}

impl<'a, T: Resource + Clone + 'static> Drop for ResGuard<'a, T> {
    fn drop(&mut self) {
        if let Some(v) = self.val.take() {
            self.world
                .insertResource(Arc::<str>::from(self.key.as_str()), Arc::new(v) as Arc<dyn Resource>);
        }
    }
}

pub trait QuerySpec {
    type Item;
    fn fetch(world: &World) -> Vec<Self::Item>;
}

impl<T: Component + Clone + 'static> QuerySpec for &T {
    type Item = T;
    fn fetch(world: &World) -> Vec<Self::Item> {
        let cname = component_key::<T>();
        world
            .queryEntities(&vec![Arc::<str>::from(cname.as_str())], &vec![])
            .into_iter()
            .filter_map(|e| {
                world
                    .getComponent(&e, Arc::<str>::from(cname.as_str()))
                    .and_then(|c| c.boring_as_any().downcast_ref::<T>().cloned())
            })
            .collect()
    }
}

impl<A: Component + Clone + 'static> QuerySpec for (Entity, &A) {
    type Item = (Entity, A);
    fn fetch(world: &World) -> Vec<Self::Item> {
        let ca = component_key::<A>();
        world
            .queryEntities(&vec![Arc::<str>::from(ca.as_str())], &vec![])
            .into_iter()
            .filter_map(|e| {
                let a = world
                    .getComponent(&e, Arc::<str>::from(ca.as_str()))
                    .and_then(|c| c.boring_as_any().downcast_ref::<A>().cloned())?;
                Some((e, a))
            })
            .collect()
    }
}

impl<A: Component + Clone + 'static, B: Component + Clone + 'static> QuerySpec for (&A, &B) {
    type Item = (A, B);
    fn fetch(world: &World) -> Vec<Self::Item> {
        let ca = component_key::<A>();
        let cb = component_key::<B>();
        world
            .queryEntities(
                &vec![Arc::<str>::from(ca.as_str()), Arc::<str>::from(cb.as_str())],
                &vec![],
            )
            .into_iter()
            .filter_map(|e| {
                let a = world
                    .getComponent(&e, Arc::<str>::from(ca.as_str()))
                    .and_then(|c| c.boring_as_any().downcast_ref::<A>().cloned())?;
                let b = world
                    .getComponent(&e, Arc::<str>::from(cb.as_str()))
                    .and_then(|c| c.boring_as_any().downcast_ref::<B>().cloned())?;
                Some((a, b))
            })
            .collect()
    }
}

impl<A: Component + Clone + 'static, B: Component + Clone + 'static, C: Component + Clone + 'static>
    QuerySpec for (&A, &B, &C)
{
    type Item = (A, B, C);
    fn fetch(world: &World) -> Vec<Self::Item> {
        let ca = component_key::<A>();
        let cb = component_key::<B>();
        let cc = component_key::<C>();
        world
            .queryEntities(
                &vec![
                    Arc::<str>::from(ca.as_str()),
                    Arc::<str>::from(cb.as_str()),
                    Arc::<str>::from(cc.as_str()),
                ],
                &vec![],
            )
            .into_iter()
            .filter_map(|e| {
                let a = world
                    .getComponent(&e, Arc::<str>::from(ca.as_str()))
                    .and_then(|c| c.boring_as_any().downcast_ref::<A>().cloned())?;
                let b = world
                    .getComponent(&e, Arc::<str>::from(cb.as_str()))
                    .and_then(|c| c.boring_as_any().downcast_ref::<B>().cloned())?;
                let c = world
                    .getComponent(&e, Arc::<str>::from(cc.as_str()))
                    .and_then(|c| c.boring_as_any().downcast_ref::<C>().cloned())?;
                Some((a, b, c))
            })
            .collect()
    }
}

pub struct QueryState<Q: QuerySpec> {
    _marker: std::marker::PhantomData<Q>,
}

impl<Q: QuerySpec> QueryState<Q> {
    pub fn iter(&self, world: &World) -> std::vec::IntoIter<Q::Item> {
        Q::fetch(world).into_iter()
    }
    pub fn single(&self, world: &World) -> Result<Q::Item, &'static str> {
        let mut items = Q::fetch(world);
        if items.len() == 1 {
            Ok(items.remove(0))
        } else {
            Err("expected single entity")
        }
    }
}

pub trait WorldExt {
    fn resource<T: Resource + Clone + 'static>(&self) -> T;
    fn get_resource<T: Resource + Clone + 'static>(&self) -> Option<T>;
    fn resource_mut<T: Resource + Clone + 'static>(&mut self) -> ResGuard<'_, T>;
    fn query<Q: QuerySpec>(&mut self) -> QueryState<Q>;
    fn get<T: Component + Clone + 'static>(&self, e: Entity) -> Option<T>;
}

impl WorldExt for World {
    fn resource<T: Resource + Clone + 'static>(&self) -> T {
        let key = resource_key::<T>();
        self.getResource(Arc::<str>::from(key.as_str()))
            .and_then(|r| r.boring_as_any().downcast_ref::<T>().cloned())
            .unwrap_or_else(|| panic!("missing resource: {key}"))
    }

    fn get_resource<T: Resource + Clone + 'static>(&self) -> Option<T> {
        let key = resource_key::<T>();
        self.getResource(Arc::<str>::from(key.as_str()))
            .and_then(|r| r.boring_as_any().downcast_ref::<T>().cloned())
    }

    fn resource_mut<T: Resource + Clone + 'static>(&mut self) -> ResGuard<'_, T> {
        let key = resource_key::<T>();
        let val = self.resource::<T>();
        ResGuard {
            world: self,
            key,
            val: Some(val),
        }
    }

    fn query<Q: QuerySpec>(&mut self) -> QueryState<Q> {
        QueryState {
            _marker: std::marker::PhantomData,
        }
    }

    fn get<T: Component + Clone + 'static>(&self, e: Entity) -> Option<T> {
        let cname = component_key::<T>();
        self.getComponent(&e, Arc::<str>::from(cname.as_str()))
            .and_then(|c| c.boring_as_any().downcast_ref::<T>().cloned())
    }
}

pub trait ButtonInputExt<T> {
    fn press(&mut self, key: T);
    fn release(&mut self, key: T);
    fn clear_just_pressed(&mut self, key: T);
}

impl<T: std::fmt::Debug + Clone> ButtonInputExt<T> for ButtonInput<T> {
    fn press(&mut self, key: T) {
        self.pressKey(Arc::<str>::from(format!("{key:?}")));
    }
    fn release(&mut self, key: T) {
        self.releaseKey(Arc::<str>::from(format!("{key:?}")));
    }
    fn clear_just_pressed(&mut self, key: T) {
        let k = format!("{key:?}");
        self.releaseKey(Arc::<str>::from(k));
        self.clearFrame();
    }
}

pub trait TimeExt {
    fn advance_by(&mut self, d: Duration);
}

impl TimeExt for Time {
    fn advance_by(&mut self, d: Duration) {
        self.advanceBy(d.as_secs_f64());
    }
}
