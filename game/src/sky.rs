//! The light of the island, from afternoon to night: where the sun stands, its colour, the sky's and the
//! haze's, the stars, and how brightly the lamps burn against it.
//!
//! The tier says which light the island is in for each count of 1.2's puzzles solved (`Game::light_at`).
//! It moves while the wake after a pass plays, and at no other time. Night is bright on purpose: every
//! station has to read as well in it as on an overcast day, because 1.1's jobs and any replay can happen
//! then too.
//!
//! `GAME_LIGHT` holds the light still, whatever the save says: a name (`dusk`, `night`) starts there, and
//! F8 steps through all six.

use crate::intro::Intro;
use crate::island::Sites;
use crate::scenery::{Dome, Giant, Stars, SunDisc};
use crate::state::{BuildWorld, FIRST_LIGHT, Game, Mode, PER_CHAPTER, WorldEntity};
use crate::waking::Waking;
use bevy::prelude::*;
use physics_core::content::Light;

/// From the landing site towards the ringed giant, which is the moon of the night.
pub fn toward_giant() -> Vec3 {
    Vec3::new(0.55, 0.28, -0.79).normalize()
}

/// One light. Colours are sRGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    /// From the island towards the sun, which may be under the horizon.
    pub toward_sun: Vec3,
    /// Towards where most of the light comes from: the sun while it is up, the glow it leaves in the sky,
    /// then the giant. It never comes from too low for the ground to catch it.
    pub toward_light: Vec3,
    /// The colour of that light, and how bright it is on a surface facing it, in lux.
    pub sun: Color,
    pub illuminance: f32,
    /// What the sky lights from every side: the colour of the shadows.
    pub fill: Color,
    pub fill_brightness: f32,
    pub zenith: Color,
    /// The sky at the horizon, which the haze fades everything towards.
    pub horizon: Color,
    /// The horizon under the sun, warmed by it.
    pub glow: Color,
    /// The haze in the light's direction, lit by it; its alpha is how strongly.
    pub haze_in_the_sun: Color,
    /// How far one can see before the haze takes everything, in metres.
    pub visibility: f32,
    /// How far the stars are out, from 0 to 1.
    pub stars: f32,
    /// How bright the giant and the moon are against their colour by day.
    pub giant: f32,
    /// How strongly the lamps light the ground around them, from 0 by day to 1 at night.
    pub lamps: f32,
}

impl Sky {
    pub fn of(light: Light) -> Sky {
        // Most of the sun's way down is in the south-west.
        let west = |up: f32| Vec3::new(-0.86, up, 0.50).normalize();
        match light {
            // A low sun in the south-west throws long shadows to the north-east; its warm light
            // against the cool blue of the sky in the shadows is the look of a late afternoon. The
            // sun is only a little warm, so the turf stays teal: most of the gold is in the sky
            // and the haze around it.
            Light::Afternoon => Sky {
                // About 35 degrees up: the tops of things get less of its light than under a high
                // sun, and the faces turned to it more, so it is brighter than a noon sun.
                toward_sun: Vec3::new(-0.70, 0.60, 0.48).normalize(),
                toward_light: Vec3::new(-0.70, 0.60, 0.48).normalize(),
                sun: Color::srgb(1.0, 0.92, 0.80),
                illuminance: 12_000.0,
                fill: Color::srgb(0.58, 0.75, 1.0),
                fill_brightness: 700.0,
                zenith: Color::srgb(0.20, 0.52, 0.72),
                horizon: Color::srgb(0.72, 0.87, 0.86),
                glow: Color::srgb(1.0, 0.88, 0.72),
                haze_in_the_sun: Color::srgba(1.0, 0.84, 0.62, 0.4),
                visibility: 820.0,
                stars: 0.0,
                giant: 1.0,
                lamps: 0.0,
            },
            // The sun lower and golder, and the shadows longer.
            Light::LateAfternoon => Sky {
                toward_sun: west(0.34),
                toward_light: west(0.38),
                sun: Color::srgb(1.0, 0.82, 0.58),
                illuminance: 11_500.0,
                fill: Color::srgb(0.60, 0.72, 1.0),
                fill_brightness: 780.0,
                zenith: Color::srgb(0.20, 0.46, 0.70),
                horizon: Color::srgb(0.86, 0.83, 0.74),
                glow: Color::srgb(1.0, 0.76, 0.46),
                haze_in_the_sun: Color::srgba(1.0, 0.74, 0.44, 0.5),
                visibility: 800.0,
                stars: 0.0,
                giant: 1.0,
                lamps: 0.1,
            },
            // The sun on the horizon, and the whole west red with it.
            Light::Sunset => Sky {
                toward_sun: west(0.045),
                toward_light: west(0.27),
                sun: Color::srgb(1.0, 0.60, 0.38),
                illuminance: 9_500.0,
                fill: Color::srgb(0.74, 0.72, 0.98),
                fill_brightness: 900.0,
                zenith: Color::srgb(0.24, 0.36, 0.62),
                horizon: Color::srgb(0.88, 0.66, 0.60),
                glow: Color::srgb(1.0, 0.44, 0.22),
                haze_in_the_sun: Color::srgba(1.0, 0.48, 0.26, 0.6),
                visibility: 780.0,
                stars: 0.0,
                giant: 1.05,
                lamps: 0.35,
            },
            // The sun gone, the west still glowing: soft light from high in that half of the sky.
            Light::Dusk => Sky {
                toward_sun: west(-0.16),
                toward_light: Vec3::new(-0.55, 0.75, 0.32).normalize(),
                sun: Color::srgb(0.90, 0.76, 0.92),
                illuminance: 4_600.0,
                fill: Color::srgb(0.66, 0.68, 1.0),
                fill_brightness: 960.0,
                zenith: Color::srgb(0.13, 0.21, 0.46),
                horizon: Color::srgb(0.58, 0.48, 0.64),
                glow: Color::srgb(0.96, 0.48, 0.34),
                haze_in_the_sun: Color::srgba(0.90, 0.50, 0.46, 0.2),
                visibility: 780.0,
                stars: 0.25,
                giant: 1.1,
                lamps: 0.65,
            },
            // Deep blue, with the first stars.
            Light::LateDusk => Sky {
                toward_sun: west(-0.30),
                toward_light: Vec3::new(0.10, 0.92, -0.20).normalize(),
                sun: Color::srgb(0.70, 0.78, 1.0),
                illuminance: 4_000.0,
                fill: Color::srgb(0.56, 0.65, 1.0),
                fill_brightness: 880.0,
                zenith: Color::srgb(0.06, 0.11, 0.30),
                horizon: Color::srgb(0.26, 0.31, 0.54),
                glow: Color::srgb(0.56, 0.38, 0.50),
                haze_in_the_sun: Color::srgba(0.40, 0.44, 0.70, 0.1),
                visibility: 800.0,
                stars: 0.7,
                giant: 1.25,
                lamps: 0.9,
            },
            // The giant for a moon, lighting the ground a cool blue.
            Light::Night => Sky {
                toward_sun: west(-0.45),
                toward_light: (toward_giant() + Vec3::Y * 0.45).normalize(),
                sun: Color::srgb(0.68, 0.82, 1.0),
                illuminance: 4_600.0,
                fill: Color::srgb(0.48, 0.62, 1.0),
                fill_brightness: 760.0,
                zenith: Color::srgb(0.025, 0.05, 0.16),
                horizon: Color::srgb(0.11, 0.19, 0.36),
                glow: Color::srgb(0.13, 0.20, 0.37),
                haze_in_the_sun: Color::srgba(0.40, 0.55, 0.80, 0.15),
                visibility: 850.0,
                stars: 1.0,
                giant: 1.5,
                lamps: 1.0,
            },
        }
    }

    /// The light part of the way from this one to another.
    pub fn towards(&self, to: &Sky, t: f32) -> Sky {
        if t <= 0.0 {
            return *self;
        }
        if t >= 1.0 {
            return *to;
        }
        let colour = |a: Color, b: Color| {
            let (a, b) = (a.to_linear(), b.to_linear());
            Color::LinearRgba(LinearRgba::from_vec4(a.to_vec4().lerp(b.to_vec4(), t)))
        };
        let number = |a: f32, b: f32| a + (b - a) * t;
        let turn = |a: Vec3, b: Vec3| a.lerp(b, t).normalize();
        Sky {
            toward_sun: turn(self.toward_sun, to.toward_sun),
            toward_light: turn(self.toward_light, to.toward_light),
            sun: colour(self.sun, to.sun),
            illuminance: number(self.illuminance, to.illuminance),
            fill: colour(self.fill, to.fill),
            fill_brightness: number(self.fill_brightness, to.fill_brightness),
            zenith: colour(self.zenith, to.zenith),
            horizon: colour(self.horizon, to.horizon),
            glow: colour(self.glow, to.glow),
            haze_in_the_sun: colour(self.haze_in_the_sun, to.haze_in_the_sun),
            visibility: number(self.visibility, to.visibility),
            stars: number(self.stars, to.stars),
            giant: number(self.giant, to.giant),
            lamps: number(self.lamps, to.lamps),
        }
    }

    /// The haze as the camera draws it: clear near the avatar, thickening with the square of the
    /// distance, so it takes the far shore and the islands on the horizon, not the puzzle in front of
    /// the player.
    pub fn haze(&self) -> DistanceFog {
        DistanceFog {
            color: self.horizon,
            directional_light_color: self.haze_in_the_sun,
            directional_light_exponent: 12.0,
            falloff: FogFalloff::from_visibility_squared(self.visibility),
        }
    }

    fn light(&self) -> Transform {
        Transform::default().looking_to(-self.toward_light, Vec3::Y)
    }
}

/// The light the island is in now.
#[derive(Resource, Debug)]
pub struct SkyNow(pub Sky);

/// A light held still for a check, whatever the save says (`GAME_LIGHT`, or a script).
#[derive(Resource, Debug, Default)]
pub struct HeldLight {
    pub light: Option<Light>,
    /// Whether F8 steps through the lights.
    steps: bool,
}

/// The light with this name, however it is written: `LateDusk`, `late dusk`, `late-dusk`.
pub fn named(name: &str) -> Option<Light> {
    let plain = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    Light::ALL.into_iter().find(|light| plain(&format!("{light:?}")) == plain(name))
}

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        let held = std::env::var("GAME_LIGHT").ok().map(|name| {
            let light = named(&name).unwrap_or_else(|| {
                warn!("GAME_LIGHT: there is no light called '{name}', so it starts in the afternoon");
                Light::Afternoon
            });
            HeldLight { light: Some(light), steps: true }
        });
        let now = Sky::of(held.as_ref().and_then(|h| h.light).unwrap_or(Light::Afternoon));
        app.insert_resource(ClearColor(now.horizon))
            .insert_resource(SkyNow(now))
            .insert_resource(held.unwrap_or_default())
            .add_systems(Startup, spawn_light)
            .add_systems(BuildWorld, spawn_pools)
            .add_systems(Update, light_pools.after(shine))
            .add_systems(Update, (step_through, follow, shine.run_if(resource_changed::<SkyNow>)).chain().after(crate::waking::play));
    }
}

/// The one light with shadows. It is the sun, then the glow the sun leaves, then the giant.
fn spawn_light(mut commands: Commands, now: Res<SkyNow>) {
    let sky = now.0;
    commands.spawn((DirectionalLight { illuminance: sky.illuminance, color: sky.sun, shadow_maps_enabled: true, ..default() }, sky.light()));
    commands.insert_resource(GlobalAmbientLight { color: sky.fill, brightness: sky.fill_brightness, ..default() });
}

/// The light a builders' lamp throws round it. It is there all day, and shows once the sky is dark.
#[derive(Component)]
struct Pool {
    /// The machine whose waking lights the lamp.
    machine: usize,
    lumens: f32,
}

/// A pool at every lantern, and a wide one at the harbour lamp once it is lit.
fn spawn_pools(mut commands: Commands, sites: Res<Sites>) {
    let mut pool = |machine: usize, lumens: f32, range: f32, at: Vec3| {
        commands.spawn((
            WorldEntity,
            Pool { machine, lumens },
            PointLight { color: Color::srgb(0.72, 0.92, 1.0), intensity: 0.0, range, shadow_maps_enabled: false, ..default() },
            Transform::from_translation(at),
        ));
    };
    for (foot, &machine) in sites.lanterns.iter().zip(&sites.lantern_machine) {
        pool(machine, 190_000.0, 15.0, *foot + Vec3::Y * 3.1);
    }
    // The harbour lamp's light comes on with the break's console, which its wake reaches next.
    let harbour = sites.branch.lamp_light + Vec3::Y * 1.4;
    pool(PER_CHAPTER * FIRST_LIGHT + 2, 700_000.0, 34.0, harbour);
}

fn light_pools(now: Res<SkyNow>, waking: Res<Waking>, mut pools: Query<(&Pool, &mut PointLight)>) {
    for (pool, mut light) in &mut pools {
        let intensity = if waking.console_awake(pool.machine) { pool.lumens * now.0.lamps } else { 0.0 };
        if light.intensity != intensity {
            light.intensity = intensity;
        }
    }
}

fn step_through(keys: Res<ButtonInput<KeyCode>>, mut held: ResMut<HeldLight>) {
    if held.steps && keys.just_pressed(KeyCode::F8) {
        let at = held.light.and_then(|l| Light::ALL.iter().position(|&x| x == l)).unwrap_or(0);
        held.light = Some(Light::ALL[(at + 1) % Light::ALL.len()]);
        info!("the light is {:?}", held.light);
    }
}

/// The light the world shows: the one its woken machines give, moving to the next while a wake plays.
/// The intro is an afternoon, and the picture comes round to the save's light as it hands over.
fn follow(mode: Option<Res<State<Mode>>>, game: Res<Game>, waking: Res<Waking>, intro: Option<Res<Intro>>, held: Res<HeldLight>, mut now: ResMut<SkyNow>) {
    let mut sky = match held.light {
        Some(light) => Sky::of(light),
        None => {
            let from = Sky::of(game.light_at(waking.shown));
            match waking.play {
                Some(play) => from.towards(&Sky::of(game.light_at(waking.coming())), play.progress()),
                None => from,
            }
        }
    };
    if mode.is_some_and(|m| *m.get() == Mode::Menu)
        && let Some(intro) = intro
    {
        sky = Sky::of(Light::Afternoon).towards(&sky, intro.handed_over());
    }
    if now.0 != sky {
        now.0 = sky;
    }
}

/// Everything drawn in the sky's own colours. The sea takes its own (see `water`).
#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn shine(
    now: Res<SkyNow>,
    mut clear: ResMut<ClearColor>,
    mut fill: ResMut<GlobalAmbientLight>,
    light: Option<Single<(&mut DirectionalLight, &mut Transform), Without<SunDisc>>>,
    fog: Option<Single<&mut DistanceFog>>,
    dome: Option<Single<&Mesh3d, With<Dome>>>,
    disc: Option<Single<(&mut Transform, &MeshMaterial3d<StandardMaterial>), With<SunDisc>>>,
    stars: Option<Single<(&mut Visibility, &MeshMaterial3d<StandardMaterial>), With<Stars>>>,
    bodies: Query<(&Giant, &MeshMaterial3d<StandardMaterial>)>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    let sky = now.0;
    clear.0 = sky.horizon;
    (fill.color, fill.brightness) = (sky.fill, sky.fill_brightness);
    if let Some(light) = light {
        let (mut light, mut at) = light.into_inner();
        (light.color, light.illuminance) = (sky.sun, sky.illuminance);
        *at = sky.light();
    }
    if let Some(mut fog) = fog {
        **fog = sky.haze();
    }
    if let Some(mut mesh) = dome.and_then(|d| meshes.get_mut(&d.0)) {
        crate::scenery::paint_dome(&mut mesh, &sky);
    }
    if let Some(disc) = disc {
        let (mut at, material) = disc.into_inner();
        at.translation = crate::scenery::disc_at(&sky);
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.base_color = crate::scenery::disc_colour(&sky);
        }
    }
    if let Some(stars) = stars {
        let (mut shown, material) = stars.into_inner();
        shown.set_if_neq(if sky.stars > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.base_color = Color::WHITE.with_alpha(sky.stars);
        }
    }
    for (body, material) in &bodies {
        if let Some(mut material) = materials.get_mut(&material.0) {
            let c = body.0.to_linear();
            material.base_color = Color::LinearRgba(LinearRgba::new(c.red * sky.giant, c.green * sky.giant, c.blue * sky.giant, c.alpha));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn elevation(v: Vec3) -> f32 {
        v.y.asin().to_degrees()
    }

    /// How bright level ground is in a light: what the light and the sky give it together.
    fn on_the_ground(sky: &Sky) -> f32 {
        let c = |c: Color| c.to_linear().luminance();
        sky.illuminance / std::f32::consts::PI * sky.toward_light.y * c(sky.sun) + sky.fill_brightness * c(sky.fill)
    }

    #[test]
    fn the_afternoon_sun_is_low_in_the_west() {
        let sky = Sky::of(Light::Afternoon);
        let up = elevation(sky.toward_sun);
        assert!((20.0..40.0).contains(&up), "{up} degrees");
        assert!(sky.toward_sun.x < 0.0, "west is -x");
        // The sun is warmer than the sky's light in the shadows.
        let (sun, fill) = (sky.sun.to_srgba(), sky.fill.to_srgba());
        assert!(sun.red > sun.blue && fill.blue > fill.red);
    }

    #[test]
    fn the_sun_goes_down_and_the_stars_and_the_lamps_come_out() {
        let skies = Light::ALL.map(Sky::of);
        for pair in skies.windows(2) {
            assert!(pair[1].toward_sun.y < pair[0].toward_sun.y, "the sun sinks at every step");
            assert!(pair[1].stars >= pair[0].stars && pair[1].lamps > pair[0].lamps);
        }
        let up = skies.map(|s| elevation(s.toward_sun));
        assert!((0.0..6.0).contains(&up[2]), "at sunset the sun is on the horizon: {up:?}");
        assert!(up[3] < -4.0, "at dusk it has gone: {up:?}");
        assert!(skies[2].stars == 0.0 && skies[5].stars == 1.0);
    }

    #[test]
    fn night_is_bright_enough_to_work_in() {
        // At least a third of the afternoon's light on level ground, from high enough to reach it: about
        // an overcast day.
        let day = on_the_ground(&Sky::of(Light::Afternoon));
        for light in Light::ALL {
            let sky = Sky::of(light);
            let share = on_the_ground(&sky) / day;
            assert!(share > 0.33, "{light:?} gives the ground {share:.2} of the afternoon's light");
            assert!(elevation(sky.toward_light) > 12.0, "{light:?}");
        }
    }

    #[test]
    fn one_light_blends_into_the_next() {
        for pair in Light::ALL.windows(2) {
            let (a, b) = (Sky::of(pair[0]), Sky::of(pair[1]));
            assert_eq!((a.towards(&b, 0.0), a.towards(&b, 1.0)), (a, b));
            let half = a.towards(&b, 0.5);
            assert!(half.toward_light.is_normalized() && half.toward_sun.is_normalized());
            assert!((half.illuminance - (a.illuminance + b.illuminance) / 2.0).abs() < 1.0);
        }
    }

    #[test]
    fn lights_are_known_by_name() {
        for (name, light) in [("night", Light::Night), ("late-dusk", Light::LateDusk), ("Late Afternoon", Light::LateAfternoon)] {
            assert_eq!(named(name), Some(light));
        }
        assert_eq!(named("teatime"), None);
    }
}
