//! Sound-effect recipes: every game event has a synthesized voice.
//!
//! Before this subsystem the game's entire soundscape was `print!("\x07")`
//! — the terminal bell — fired identically for eating, dying, levelling
//! up, and menu moves, and sprayed into stdout during headless runs.
//! Now each [`AudioEvent`] renders to its own short synthesized phrase:
//! eating climbs a pentatonic ladder with the combo counter, death falls,
//! level-ups arpeggiate, offers chime. The same PCM feeds the terminal
//! player and the web `WebAudio` backend.

use super::synth::{Envelope, Note, PcmBuffer, Waveform, render_notes};

/// Things that happened in the game and deserve a sound.
///
/// The game queues these (see `Game::drain_audio_events`); frontends
/// render and play them. Headless runs simply never drain, so nothing
/// leaks into stdout any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioEvent {
    /// Ate food; `combo` is the current eat streak (pitch ladder).
    Eat { combo: u32 },
    /// Ate bonus food.
    BonusEat,
    /// Ate poison food / took damage without dying.
    Hurt,
    /// Picked up a power-up.
    PowerUp,
    /// A merchant visit or level-up choice was banked as an offer.
    OfferBanked,
    /// Opened a banked offer screen.
    OfferOpened,
    /// Gained a player level.
    LevelUp,
    /// Lost a life (respawn countdown follows).
    Died,
    /// Run over.
    GameOver,
    /// Won the run / cleared the level.
    Victory,
    /// Menu cursor moved.
    UiMove,
    /// Menu entry activated.
    UiSelect,
    /// Backed out of a screen.
    UiBack,
    /// Laser fired.
    Shoot,
    /// Something exploded.
    Explosion,
    /// The living arena telegraphed / raised a new wall pattern.
    ArenaShift,
    /// Ate a food the ghost rival also ate; `delta_ticks` is the split
    /// (positive = player reached that food first).
    GhostSplit { delta_ticks: i32 },
    /// Completed a run contract; `streak` is the consecutive-completion
    /// count, which lifts the fanfare.
    ContractComplete { streak: u32 },
    /// A run contract expired unfulfilled.
    ContractFailed,
    /// A live AI rival entered (or returned to) the arena.
    RivalEnter,
    /// A live AI rival ate the food/bonus you were routing for.
    RivalSteal,
    /// A live AI rival went down; bounty paid.
    RivalDown,
    /// Cleared an expedition route node; `depth` lifts the fanfare.
    ExpeditionNode { depth: u32 },
    /// Took an expedition relic (or Second Wind saved the run).
    ExpeditionRelic,
    /// Playback crossed (or jumped to) a replay highlight.
    ReplayHighlight,
    /// A seeded run was locked in (entered, daily, or retried).
    SeedLocked,
    /// An Academy lesson started.
    LessonStart,
    /// An Academy lesson was cleared; `stars` lifts the fanfare.
    LessonComplete { stars: u8 },
    /// The world migrated to a new biome; `index` picks the place's
    /// root note (see `biome.rs`).
    BiomeShift { index: u8 },
    /// Used a biome terrain tile (bloom/shard/glowshroom/crystal).
    BiomeTile { index: u8 },
    /// Danger Sense warning: the board is becoming a trap;
    /// `severity` 2..=4 quickens and raises the heartbeat.
    DangerWarning { severity: u8 },
    /// Near-miss graze (or pocket escape at streak 0); the whoosh
    /// climbs with the graze streak.
    NearMiss { streak: u32 },
    /// Momentum tier climbed (1 = Surge, 2 = Overdrive); the riser
    /// climbs higher and faster with the tier.
    MomentumTier { tier: u8 },
    /// Stamina ran dry; sprint locked out.
    MomentumExhausted,
    /// Exhaustion cleared; sprint available again.
    MomentumRecovered,
    /// Harvested a wild forage patch; `stage` 0 sprout, 1 ripe,
    /// 2 golden, 3 rotten (see `forage.rs`). The pluck climbs with
    /// ripeness and sours when rotten.
    Forage { stage: u8 },
    /// Reclaimed a remnant shard; `kind` 0 heart, 1 soul, 2 echo
    /// (see `remnant.rs`). A warm minor arpeggio resolving upward;
    /// `legacy` adds the completion bell.
    Remnant { kind: u8, legacy: bool },
    /// Cast a Coilcraft body verb; `ability` 0 guard, 1 lash, 2 shed
    /// (see `coilcraft.rs`). `success` false is the dull refusal thud
    /// for a verb you cannot afford yet.
    Coilcraft { ability: u8, success: bool },
    /// Decision Deck moment (see `decision_deck.rs`); `tier` 0 Fresh
    /// open, 1 Ripening open, 2 Golden (ready or opened), 3 Stale,
    /// 4 liquidation, 5 safe-moment prompt. The phrase climbs with
    /// the card's value and sours when the window closes.
    DecisionDeck { tier: u8 },
    /// Focus HUD mode cycled (see `hud_focus.rs`); `mode` 0 Focus,
    /// 1 Full, 2 Minimal. Focus resolves up, Full opens wide,
    /// Minimal strips down to one soft tick.
    HudFocus { mode: u8 },
    /// Wayfinder moment (see `wayfinder.rs`); `moment` 0 preference
    /// cycled (`detail` = preference code), 1 Trailblazer bonus
    /// (`detail` = flow, the phrase climbs with it), 2 rival closer
    /// (`detail` = objective level), 3 route blocked.
    Wayfinder { moment: u8, detail: u8 },
    /// Reflex moment (see `reflex.rs`); `moment` 0 armed/disarmed
    /// toggled (`detail` 1 = armed), 1 dodge landed (`detail` =
    /// chain, the phrase climbs with it), 2 meter full (`detail` 1
    /// = armed), 3 fatal cell missed (`detail` 0 charge, 1
    /// cooldown, 2 no safe turn).
    Reflex { moment: u8, detail: u8 },
    /// Territory moment (see `territory.rs`); `moment` 0 overlay
    /// toggled (`detail` 1 = shown), 1 enclosure claimed
    /// (`detail` = size tier), 2 coverage milestone (`detail` =
    /// percent held).
    Territory { moment: u8, detail: u8 },
    /// Hunt moment (see `hunt.rs`); `moment` 0 markers toggled
    /// (`detail` 1 = shown), 1 prey bolted, 2 prey winded, 3
    /// prey caught (`detail` = species level 0 mouse, 1 hare,
    /// 2 fawn).
    Hunt { moment: u8, detail: u8 },
    /// Season moment (see `season.rs`); `moment` 0 front arrived,
    /// 1 season turned, 2 attuned, 3 attune refused, 4 forecast
    /// warning, 5 attune ready (`detail` = front/season level).
    Season { moment: u8, detail: u8 },
    /// Digestion moment (see `digestion.rs`); `moment` 0 gulp
    /// (`detail` = meal kind level), 1 digested (`detail` =
    /// chain, the chime climbs with it), 2 stuffed warning, 3
    /// gut view toggled (`detail` 1 = shown), 4 gut spilled at
    /// death (`detail` = meals lost).
    Digestion { moment: u8, detail: u8 },
    /// Calm Engine intensity dial cycled (see `calm.rs`); `mode`
    /// 0 Full, 1 Balanced, 2 Calm, 3 Minimal. The phrase settles
    /// lower and softer as the dial quiets.
    Calm { mode: u8 },
    /// Shadow moment (see `shadow.rs`); `moment` 0 phase changed
    /// (`detail` = phase level), 1 shadow feast (`detail` = size
    /// tier), 2 Umbral entered/left (`detail` 1 = entered), 3
    /// umbra view toggled (`detail` 1 = shown).
    Shadow { moment: u8, detail: u8 },
    /// Conductor section change (see `conductor.rs`); `moment` =
    /// new section level (0 Drift, 1 Groove, 2 Build, 3 Climax,
    /// 4 Dread, 5 Release, 6 Nocturne), `detail` = cause code.
    /// A short baton cue in the section's character: the band
    /// itself does the talking from the next barline.
    Conductor { moment: u8, detail: u8 },
    /// Serpent body language (see `serpent.rs`); `moment` = new
    /// posture level (0 Cruise .. 6 Exhausted, `detail` = the
    /// posture left), or 7 = tail rattle (`detail` = danger
    /// severity). Posture cues are breath and scale-noise; the
    /// rattle is dry, fast, and unmistakable.
    Serpent { moment: u8, detail: u8 },
    /// Chronicle moment (see `chronicle.rs`); `moment` 0 objective
    /// started, 1 objective complete, 2 major beat (`detail` =
    /// weight), 3 finale/front page, 4 page turned (`detail` =
    /// page). Paper, pencil, and a small printing press.
    Chronicle { moment: u8, detail: u8 },
    /// Scent moment (see `scent.rs`); `moment` 0..=2 sniffed
    /// food/prey/rival (`detail` = strength tier), 3 overlay
    /// toggled (`detail` 1 = shown), 4 danger scent warning,
    /// 5 tracked arrival paid. Breath, nose-noise, and a low
    /// warning growl for danger.
    Scent { moment: u8, detail: u8 },
    /// Terrain moment (see `terrain.rs`); `moment` 0 summit
    /// claimed (`detail` = level), 1 gravity bonus (`detail` =
    /// drop), 2 valley rest, 3 heightmap toggled (`detail` 1 =
    /// shown), 4 steep-climb warning. Wind, stone, and a long
    /// downhill slide.
    Terrain { moment: u8, detail: u8 },
    /// Water moment (see `water.rs`); `moment` 0 spring claimed
    /// (`detail` = level), 1 surge bonus (`detail` = streak),
    /// 2 splash, 3 overlay toggled (`detail` 1 = shown),
    /// 4 strong current, 5 flood level changed (`detail` =
    /// level + 1), 6 freeze/thaw (`detail` 1 = frozen).
    /// Droplets, current rush, and deep still water.
    Water { moment: u8, detail: u8 },
    /// Flora moment (see `flora.rs`); `moment` 0 ambush bonus
    /// (`detail` = concealed streak), 1 rustle (`detail` =
    /// cover density), 2 hidden/ambush-ready, 3 overlay
    /// toggled (`detail` 1 = shown), 4 seeds planted
    /// (`detail` = total), 5 bloom/wilt (`detail` 1 = bloom).
    /// Leaf noise, soft strikes, and growing things.
    Flora { moment: u8, detail: u8 },
    /// Wind moment (see `wind.rs`); `moment` 0 downwind
    /// bonus (`detail` = streak), 1 tailwind run, 2 gust
    /// (`detail` = speed), 3 overlay toggled (`detail` 1 =
    /// shown), 4 veer (`detail` = compass), 5 seeds blown,
    /// 6 prey winded. Air noise, soft whooshes, chimes.
    Wind { moment: u8, detail: u8 },
    /// Thermal moment (see `thermal.rs`); `moment` 0 sweet
    /// bonus (`detail` = streak/10), 1 warmed up, 2 cooled
    /// off, 3 overlay toggled (`detail` 1 = shown), 4 torpid
    /// warning, 5 overheating warning, 6 basking run.
    /// Warm pads, cool plinks, shiver and sizzle.
    Thermal { moment: u8, detail: u8 },
    /// Echo moment (see `echo.rs`); `moment` 0 silent catch
    /// (`detail` = streak/10), 1 quiet run, 2 loud warning,
    /// 3 overlay toggled (`detail` 1 = shown). Hush, soft
    /// rustles, and one honest alarm.
    Echo { moment: u8, detail: u8 },
    /// Decay moment (see `decay.rs`); `moment` 0 harvest
    /// (`detail` = fertility), 1 rich ground, 2 stench
    /// warning, 3 overlay toggled (`detail` 1 = shown).
    /// Earthy plucks, a bloom chord, one sour buzz.
    Decay { moment: u8, detail: u8 },
    /// Fire moment (see `fire.rs`); `moment` 0 ember eat
    /// (`detail` = smoke), 1 ignition/wildfire (`detail`
    /// = cells aflame), 2 burn warning, 3 overlay toggled
    /// (`detail` 1 = shown). Crackle, a rising flare, one
    /// honest alarm.
    Fire { moment: u8, detail: u8 },
    /// Mycelium moment (see `mycelium.rs`); `moment` 0
    /// harvest/tremor eat (`detail` = cap or streak
    /// tier), 1 flush (`detail` = caps standing), 2
    /// spores planted, 3 overlay toggled (`detail` 1 =
    /// shown). Soft plucks, a damp bloom, one low thump.
    Mycelium { moment: u8, detail: u8 },
    /// Pollinator moment (see `pollinator.rs`); `moment`
    /// 0 fruit/honey harvest (`detail` = ripeness or
    /// honey), 1 sting or angry robbery or hive burned,
    /// 2 pollination/superbloom/honey ready, 3 overlay
    /// toggled (`detail` 1 = shown). Bright plucks, one
    /// honest buzz.
    Pollinator { moment: u8, detail: u8 },
    /// Aviary moment (see `aviary.rs`); `moment` 0
    /// dawn chorus / murmuration / caught bird
    /// (`detail` = singers or flock), 1 alarm flush
    /// or owl strike (`detail` 15 = owl), 2 roost
    /// return / seed drop / fledging, 3 overlay
    /// toggled (`detail` 1 = shown). Real birdsong
    /// shapes: chirps, trills, one honest alarm.
    Aviary { moment: u8, detail: u8 },
    /// Burrow moment (see `burrow.rs`); `moment` 0
    /// worm feast / worm eaten / mole caught
    /// (`detail` 15 = mole), 1 mole fled / prey dove
    /// / flood collapse, 2 molehill / shelter /
    /// relocation / recolonization, 3 overlay
    /// toggled (`detail` 1 = shown). Earth sounds:
    /// soft thuds, wet pops, one honest scrabble.
    Burrow { moment: u8, detail: u8 },
    /// Dew moment (see `dew.rs`); `moment` 0 dewfall
    /// / drink / pearl (`detail` 15 = pearl), 1
    /// hoarfrost / fog bank / frostbite, 2 burn-off
    /// / melt, 3 overlay toggled (`detail` 1 =
    /// shown). Morning sounds: glassy droplets, one
    /// cold crackle.
    Dew { moment: u8, detail: u8 },
    /// Firefly moment (see `firefly.rs`); `moment` 0
    /// emergence / synchrony (`detail` 15 = wave), 1
    /// caught / lantern lit, 2 scatter / lights out,
    /// 3 overlay toggled (`detail` 1 = shown). Dusk
    /// sounds: soft chimes rising together.
    Firefly { moment: u8, detail: u8 },
    /// Tide moment (see `tide.rs`); `moment` 0 high
    /// water / spring / surge (`detail` 15 = spring
    /// or surge), 1 gift collected, 2 low water /
    /// washed away, 3 overlay toggled (`detail` 1 =
    /// shown). Shore sounds: a low swell breathing
    /// in and out.
    Tide { moment: u8, detail: u8 },
    /// Butterfly moment (see `butterfly.rs`); `moment`
    /// 0 emergence / kaleidoscope (`detail` 15 =
    /// witnessed or gathered), 1 escort joined /
    /// nectar, 2 scatter / roost, 3 overlay toggled
    /// (`detail` 1 = shown). Day sounds: two soft
    /// wing-flutter glissandi, up then down.
    Butterfly { moment: u8, detail: u8 },
    /// Frog moment (see `frog.rs`); `moment` 0 full
    /// chorus (`detail` = voices), 1 duet phrase /
    /// witnessed maturation, 2 plop / silence, 3
    /// overlay toggled (`detail` 1 = shown). Pond
    /// sounds: low croaks answering each other.
    Frog { moment: u8, detail: u8 },
    /// Dragonfly moment (see `dragonfly.rs`);
    /// `moment` 0 squadron (`detail` = wings), 1
    /// draft / witnessed maturation, 2 scatter /
    /// grounding, 3 overlay toggled (`detail` 1 =
    /// shown). Patrol sounds: wing hums darting past.
    Dragonfly { moment: u8, detail: u8 },
    /// Snail moment (see `snail.rs`); `moment` 0
    /// procession (`detail` = grazing), 1 pace /
    /// witnessed maturation, 2 retreat / sealing,
    /// 3 overlay toggled (`detail` 1 = shown).
    /// Parade sounds: slow radula rasps.
    Snail { moment: u8, detail: u8 },
    /// Hedgehog moment (see `hedgehog.rs`); `moment` 0
    /// snuffle (`detail` = foraging), 1 amble /
    /// witnessed maturation, 2 curl / sealing,
    /// 3 overlay toggled (`detail` 1 = shown),
    /// 4 anointing / courtship / wake, 5 witness
    /// verb paid, 6 founding / emergence.
    /// Ramble sounds: busy snuffles.
    Hedgehog { moment: u8, detail: u8 },
    /// Raccoon moment (see `raccoon.rs`); `moment` 0
    /// gaze (`detail` = out), 1 shadow / intercept /
    /// witnessed maturation, 2 scatter / torpor,
    /// 3 overlay toggled (`detail` 1 = shown),
    /// 4 washing, 5 raid. Prowl sounds: churrs and
    /// splashes.
    Raccoon { moment: u8, detail: u8 },
    /// Skunk moment (see `skunk.rs`); `moment` 0
    /// surfeit (`detail` = out), 1 escort / respect
    /// / witnessed maturation, 2 stamp / torpor,
    /// 3 overlay toggled (`detail` 1 = shown),
    /// 4 digging, 5 spray / musk. Meadow sounds:
    /// soft stamps and a hiss.
    Skunk { moment: u8, detail: u8 },
    /// Opossum moment (see `opossum.rs`); `moment`
    /// 0 passel (`detail` = out), 1 vigil /
    /// witnessed maturation, 2 feign / torpor /
    /// dropped, 3 overlay toggled (`detail` 1 =
    /// shown), 4 snuffling / hanging, 5 revival /
    /// scent. Thicket sounds: soft chitters and a
    /// held breath.
    Opossum { moment: u8, detail: u8 },
    /// Porcupine moment (see `porcupine.rs`);
    /// `moment` 0 prickle (`detail` = out), 1
    /// respect / escort / witnessed maturation,
    /// 2 bristle / torpor / quills shed, 3
    /// overlay toggled (`detail` 1 = shown), 4
    /// gnawing, 5 quills lowered / fresh quills.
    /// Night-woods sounds: quill rattles and
    /// bark gnaws.
    Porcupine { moment: u8, detail: u8 },
    /// Armadillo moment (see `armadillo.rs`);
    /// `moment` 0 roll (`detail` = out), 1
    /// respect / escort / witnessed maturation,
    /// 2 leap / rolled shut / torpor, 3 overlay
    /// toggled (`detail` 1 = shown), 4 digging,
    /// 5 unrolled / burrow mouth. Night-ground
    /// sounds: shell knocks and digging scrapes.
    Armadillo { moment: u8, detail: u8 },
    /// Platypus moment (see `platypus.rs`);
    /// `moment` 0 creek gathering (`detail` =
    /// out), 1 reading / escort / witnessed
    /// maturation, 2 splash-flee / spur /
    /// torpor, 3 overlay toggled (`detail` 1 =
    /// shown), 4 diving / chewing, 5
    /// resurfaced / bank slide. Creek sounds:
    /// bill splashes and pouch chews.
    Platypus { moment: u8, detail: u8 },
    /// Pangolin moment (see `pangolin.rs`);
    /// `moment` 0 scent meeting (`detail` =
    /// out), 1 guard / witnessed maturation,
    /// 2 curl / torpor, 3 overlay toggled
    /// (`detail` 1 = shown), 4 feeding / mound
    /// depleted, 5 uncurled / scent burrow.
    /// Night-ground sounds: scale knocks and
    /// tongue flicks.
    Pangolin { moment: u8, detail: u8 },
    /// Chameleon moment (see `chameleon.rs`);
    /// `moment` 0 canopy gathering (`detail` =
    /// perched), 1 witnessed strike / witnessed
    /// maturation, 2 flush / torpor, 3 overlay
    /// toggled (`detail` 1 = shown), 4 tongue
    /// strike / swarm thinned, 5 settled / shed
    /// skin. Canopy sounds: leaf rustles and
    /// tongue snaps.
    Chameleon { moment: u8, detail: u8 },
    /// Axolotl moment (see `axolotl.rs`);
    /// `moment` 0 pond gathering (`detail` =
    /// out), 1 witnessed gulp / regrowth /
    /// maturation, 2 startle / torpor, 3
    /// overlay toggled (`detail` 1 = shown),
    /// 4 gulp / bed thinned, 5 settled /
    /// trace. Pond sounds: soft water blips
    /// and gill-fan swishes.
    Axolotl { moment: u8, detail: u8 },
    /// Capybara moment (see `capybara.rs`);
    /// `moment` 0 herd gathering (`detail` =
    /// out), 1 witnessed bout / maturation, 2
    /// alarm bark / bolt / torpor, 3 overlay
    /// toggled (`detail` 1 = shown), 4 bout /
    /// lawn thinned, 5 settled / bird / trace.
    /// Bank sounds: low contact grunts, the
    /// alarm bark, and soft splashes.
    Capybara { moment: u8, detail: u8 },
    /// Meerkat moment (see `meerkat.rs`);
    /// `moment` 0 mob gathering (`detail` =
    /// out), 1 witnessed watch / maturation, 2
    /// typed alarm call / bolt / siesta, 3
    /// overlay toggled (`detail` 1 = shown), 4
    /// watch / teaching / grub thinned, 5
    /// relief / emerged / diggings. Dry-ground
    /// sounds: sentinel contact chirps and the
    /// sharp alarm bark.
    Meerkat { moment: u8, detail: u8 },
    /// Kangaroo moment (see `kangaroo.rs`);
    /// `moment` 0 mob gathering (`detail` =
    /// out), 1 witnessed bout / maturation, 2
    /// thump / bound / shade rest, 3 overlay
    /// toggled (`detail` 1 = shown), 4 bout /
    /// grass thinned, 5 emerged / trail.
    /// Open-ground sounds: low thumps, soft
    /// grunts, and the thud of landing hops.
    Kangaroo { moment: u8, detail: u8 },
    /// Wombat moment (see `wombat.rs`);
    /// `moment` 0 warren gathering
    /// (`detail` = out), 1 witnessed
    /// marking / maturation, 2 alarm dive /
    /// rump block / burrow retreat, 3
    /// overlay toggled (`detail` 1 =
    /// shown), 4 marking / root thinned, 5
    /// emerged / re-emerged / diggings.
    /// Burrow sounds: low grunts, digging
    /// scrapes, and the thud of a rump
    /// plugging its door.
    Wombat { moment: u8, detail: u8 },
    /// Echidna moment (see `echidna.rs`);
    /// `moment` 0 shuffle gathering
    /// (`detail` = out), 1 witnessed bout /
    /// maturation, 2 curl / spine ball /
    /// shade / torpor, 3 overlay toggled
    /// (`detail` 1 = shown), 4 tearing /
    /// bout done / mound depleted, 5
    /// uncurled / emerged / dig pit.
    /// Mound sounds: soft snuffles, claw
    /// scrapes, and the rapid tick of a
    /// tongue flicking.
    Echidna { moment: u8, detail: u8 },
    /// Koala moment (see `koala.rs`);
    /// `moment` 0 canopy gathering /
    /// bellow (`detail` = out), 1 witnessed
    /// bout / maturation, 2 freeze / trunk
    /// hug / torpor, 3 overlay toggled
    /// (`detail` 1 = shown), 4 feeding /
    /// bout done / stripped / marked, 5
    /// thawed / emerged / litter. Canopy
    /// sounds: deep bellows, leaf rustle,
    /// and the slow chew of a bout.
    Koala { moment: u8, detail: u8 },
    /// Bilby moment (see `bilby.rs`);
    /// `moment` 0 warren gathering / grunt
    /// (`detail` = out), 1 witnessed dig /
    /// maturation, 2 scatter / ear-flush /
    /// frost refuge, 3 overlay toggled
    /// (`detail` 1 = shown), 4 digging /
    /// bout done / patch dug out / burrow
    /// dug, 5 re-emerged / emerged / pit.
    /// Warren sounds: digging scratch,
    /// soft grunts, and sand settling.
    Bilby { moment: u8, detail: u8 },
    /// Quokka moment (see `quokka.rs`);
    /// `moment` 0 thicket gathering / grin
    /// (`detail` = out), 1 witnessed browse /
    /// maturation, 2 scatter / forearm-lick /
    /// frost refuge, 3 overlay toggled
    /// (`detail` 1 = shown), 4 browsing /
    /// bout done / shrub cropped out / cover
    /// cropped, 5 re-emerged / emerged / bite.
    /// Thicket sounds: browsing scratch,
    /// soft grins, and sand settling.
    Quokka { moment: u8, detail: u8 },
    /// Sugar glider moment (see
    /// `sugar_glider.rs`); `moment` 0 gathering /
    /// glide landed (`detail` = out), 1 witnessed
    /// bout / maturation, 2 scatter / nest shade /
    /// frost torpor, 3 overlay toggled (`detail`
    /// 1 = shown), 4 licking / bout done / tree
    /// tapped out / nest lined / bark stripped,
    /// 5 re-emerged / emerged / weeping sap.
    /// Canopy sounds: a soft membrane whoosh,
    /// contact calls, sap-licking ticks.
    SugarGlider { moment: u8, detail: u8 },
    /// Devil moment (see `devil.rs`); `moment`
    /// 0 gathering / display (`detail` = out),
    /// 1 witnessed bout / maturation, 2 scatter
    /// / yield / den shade / frost huddle, 3
    /// overlay toggled (`detail` 1 = shown), 4
    /// feeding started / bout done / clean
    /// bones / carcass appeared, 5 re-emerged /
    /// emerged / scent crossed. Mob sounds: a
    /// harsh screech, a low yawn-growl, and
    /// jaw-crunch cracks.
    Devil { moment: u8, detail: u8 },
    /// Numbat moment (see `numbat.rs`);
    /// `moment` 0 gathering / listen (`detail`
    /// = out), 1 witnessed bout / maturation,
    /// 2 dash / yield / log shade / basking, 3
    /// overlay toggled (`detail` 1 = shown), 4
    /// digging / breached / licking / bout
    /// done / hollowed / mound found, 5
    /// re-emerged / emerged / scent crossed.
    /// Drove sounds: soft chuffs, foreclaw
    /// scrapes, and rapid tongue ticks.
    Numbat { moment: u8, detail: u8 },
    /// Quoll moment (see `quoll.rs`); `moment`
    /// 0 rendezvous / marking (`detail` = out
    /// or claim), 1 witnessed kill / bout /
    /// maturation, 2 flight / devil yield /
    /// miss / shade / huddle, 3 overlay toggled
    /// (`detail` 1 = shown), 4 stalk / carrion /
    /// prey or carrion found, 5 re-emerged /
    /// emerged / den-hop / scent crossed.
    /// Hunter sounds: soft chuffs, a hiss, and
    /// the pounce thump.
    Quoll { moment: u8, detail: u8 },
    /// Bandicoot moment (see `bandicoot.rs`);
    /// `moment` 0 rendezvous / pit-digging
    /// (`detail` = out or bloom), 1 witnessed
    /// find / bout / maturation, 2 flight /
    /// predator yield / empty dig / shade /
    /// huddle, 3 overlay toggled (`detail` 1 =
    /// shown), 4 snuffle / fungi / grub or
    /// fungi found, 5 re-emerged / emerged /
    /// litter trip / spore drift crossed.
    /// Digger sounds: snuffle puffs, nose-dig
    /// scrapes, and soft grunts.
    Bandicoot { moment: u8, detail: u8 },
    /// Cricket moment (see `cricket.rs`); `moment` 0
    /// chorus (`detail` = singing), 1 listen /
    /// witnessed first song, 2 hush / silence,
    /// 3 overlay toggled (`detail` 1 = shown).
    /// Chorus sounds: high pulsed chirps.
    Cricket { moment: u8, detail: u8 },
    /// Owl moment (see `owl.rs`); `moment` 0
    /// parliament (`detail` = hunting), 1 watch /
    /// witnessed first shadow, 2 flush / silence,
    /// 3 overlay toggled (`detail` 1 = shown).
    /// Parliament sounds: high pulsed stoops.
    Owl { moment: u8, detail: u8 },
    /// Deer moment (see `deer.rs`); `moment` 0 herd
    /// (`detail` = grazing), 1 company / witnessed
    /// joining, 2 startle / bedding, 3 overlay
    /// toggled (`detail` 1 = shown). Herd sounds:
    /// low barks and a roar under them.
    Deer { moment: u8, detail: u8 },
    /// Fox moment (see `fox.rs`); `moment` 0 skulk
    /// (`detail` = hunting), 1 shadow / witnessed
    /// joining, 2 bolt / denning, 3 overlay toggled
    /// (`detail` 1 = shown). Skulk sounds: sharp
    /// barks and a scream over them.
    Fox { moment: u8, detail: u8 },
    /// Rabbit moment (see `rabbit.rs`); `moment` 0
    /// colony out (`detail` = grazing), 1 stillness /
    /// witnessed joining, 2 bolt / underground, 3
    /// overlay toggled (`detail` 1 = shown). Colony
    /// sounds: soft thumps under a high patter.
    Rabbit { moment: u8, detail: u8 },
    /// Trophic moment (see `trophic.rs`); `moment`
    /// 0 harmony held (`detail` = balance tier), 1
    /// recovery / keystone shift / diversity peak,
    /// 2 fragile web / scattered hotspot, 3 overlay
    /// toggled (`detail` 1 = shown). Web sounds: a
    /// five-level chord, producers low to apex high.
    Trophic { moment: u8, detail: u8 },
    /// Frost moment (see `frost.rs`); `moment`
    /// 0 crossing / glide / freeze-over (`detail`
    /// = span tier), 1 creak / refreeze (`detail`
    /// = crack), 2 breakthrough / thaw, 3 overlay
    /// toggled (`detail` 1 = shown). Ice sounds:
    /// glassy ticks, a creak that bends, a splash.
    Frost { moment: u8, detail: u8 },
    /// Beaver moment (see `beaver.rs`); `moment`
    /// 0 segment / dam complete / crossing
    /// (`detail` = span tier), 1 pond rose /
    /// stillness, 2 breach / alarm, 3 overlay
    /// toggled (`detail` 1 = shown). Colony
    /// sounds: wooden knocks, a tail-slap splash.
    Beaver { moment: u8, detail: u8 },
    /// Aurora moment (see `aurora.rs`); `moment`
    /// 0 first light / arc crossing (`detail` =
    /// Kp or span tier), 1 witness / corona /
    /// veil, 2 substorm / discharge, 3 overlay
    /// toggled (`detail` 1 = shown). Sky sounds:
    /// slow shimmering pads, a substorm swell.
    Aurora { moment: u8, detail: u8 },
    /// Badger moment (see `badger.rs`); `moment`
    /// 0 founding / emergence / dig / run followed
    /// (`detail` = tier), 1 feast / witness / play
    /// / return, 2 alarm / ring complete, 3 overlay
    /// toggled (`detail` 1 = shown). Clan sounds:
    /// low chuffs, digging scrapes, a bolt thump.
    Badger { moment: u8, detail: u8 },
    /// Bat moment (see `bat.rs`); `moment`
    /// 0 founding / emergence / fledge / lane
    /// followed (`detail` = tier), 1 feast /
    /// witness / echo-located / return, 2 alarm /
    /// circuit complete, 3 overlay toggled
    /// (`detail` 1 = shown). Colony sounds:
    /// high sonar chirps gliding down, a feeding
    /// buzz, a scatter flutter.
    Bat { moment: u8, detail: u8 },
    /// Otter moment (see `otter.rs`); `moment`
    /// 0 founding / romp / slide / weaning /
    /// lane followed (`detail` = tier), 1 rain
    /// run / ice / witness / splashed / return,
    /// 2 alarm / circuit complete, 3 overlay
    /// toggled (`detail` 1 = shown). Family
    /// sounds: soft chirps, water plips, a
    /// splash scatter.
    Otter { moment: u8, detail: u8 },
    /// Wolf moment (see `wolf.rs`); `moment`
    /// 0 founding / gather / takedown / weaning /
    /// trail run (`detail` = tier), 1 chorus /
    /// rival answer / pups fed / witness /
    /// marked / return, 2 alarm / boundary tour /
    /// takedown witnessed, 3 overlay toggled
    /// (`detail` 1 = shown). Pack sounds: a long
    /// rising howl, answering voices, a scatter.
    Wolf { moment: u8, detail: u8 },
    /// Lynx moment (see `lynx.rs`); `moment`
    /// 0 founding / outing / kill / dispersal /
    /// circuit run (`detail` = tier), 1 patrol /
    /// cache fed / courtship / kittens / witness /
    /// scrape read / return, 2 alarm / cache raid /
    /// wolf avoided / post tour / pounce witnessed,
    /// 3 overlay toggled (`detail` 1 = shown).
    /// Cat sounds: a short chuff, a soft yowl,
    /// a scatter hiss.
    Lynx { moment: u8, detail: u8 },
    /// Bear moment (see `bear.rs`); `moment`
    /// 0 founding / outing / catch / emergence /
    /// path run (`detail` = tier), 1 round /
    /// feeding / courtship / cubs / witness /
    /// sign read / denning / stir, 2 alarm /
    /// displacement / pack yield / tour /
    /// fishing witnessed, 3 overlay toggled
    /// (`detail` 1 = shown). Bear sounds: a
    /// low huff, a deep grumble, a scatter woof.
    Bear { moment: u8, detail: u8 },
    /// Squirrel moment (see `squirrel.rs`);
    /// `moment` 0 founding / outing / gathered /
    /// route run (`detail` = tier), 1 buried /
    /// retrieved / sprouted / kits / sign read /
    /// return, 2 alarm bark / scatter / theft /
    /// tour / bury witnessed, 3 overlay toggled
    /// (`detail` 1 = shown). Squirrel sounds: a
    /// chitter, a digging patter, a sharp bark.
    Squirrel { moment: u8, detail: u8 },
    /// Mole moment (see `mole.rs`); `moment`
    /// 0 founding / shift / caught / run
    /// followed (`detail` = tier), 1 stored /
    /// hill / larder meal / escaped / pups /
    /// sign read / return, 2 haul witnessed /
    /// hill witnessed / deep dive / flood /
    /// scatter / tour, 3 overlay toggled
    /// (`detail` 1 = shown). Mole sounds: a
    /// soft scrabble, soil patter, a thud.
    Mole { moment: u8, detail: u8 },
    /// Crane moment (see `crane.rs`); `moment`
    /// 0 founding / arrival begun / bugle /
    /// staging / circling / leader / lane
    /// (`detail` = tier), 1 dance / colts /
    /// feed / straggler / sign / return, 2
    /// landed / skein or dance witnessed /
    /// delay / departed / vigilance / flush /
    /// tour, 3 overlay toggled (`detail` 1 =
    /// shown). Crane sounds: a bugle call,
    /// wingbeats, a unison duet.
    Crane { moment: u8, detail: u8 },
    /// Weasel moment (see `weasel.rs`);
    /// `moment` 0 founding / hunt / dive /
    /// mark / run followed (`detail` = tier),
    /// 1 dance / courtship / kits / cache /
    /// sign / return, 2 kill / witnessed /
    /// ermine / scatter / tour, 3 overlay
    /// toggled (`detail` 1 = shown). Weasel
    /// sounds: a sharp chitter, bounding
    /// patter, a war-dance trill.
    Weasel { moment: u8, detail: u8 },
    /// Boar moment (see `boar.rs`); `moment`
    /// 0 founding / rooting / trail followed
    /// (`detail` = tier), 1 wallow / rub /
    /// piglets / weaning / sign / return, 2
    /// charge / stand / rut / witnessed /
    /// tour, 3 overlay toggled (`detail` 1 =
    /// shown). Boar sounds: a low grunt,
    /// rooting snuffles, a charge squeal.
    Boar { moment: u8, detail: u8 },
    /// Ant moment (see `ant.rs`); `moment`
    /// 0 founding / column / shelter /
    /// cluster, 1 honeydew / seed sown /
    /// eclosed / woke / repaired, 2 alarm /
    /// flight / witnessed / tour, 3 overlay
    /// toggled (`detail` 1 = shown). Ant
    /// sounds: stridulation clicks, a laden
    /// column's patter, the swarm's hiss.
    Ant { moment: u8, detail: u8 },
    /// Heron moment (see `heron.rs`); `moment`
    /// 0 founding / miss / ice / shelter,
    /// 1 mate / courtship / nest / feeding /
    /// dispersal, 2 strike / hatch / alarm /
    /// witnessed / tour, 3 overlay toggled
    /// (`detail` 1 = shown). Heron sounds: a
    /// harsh croak, wing whoosh, bill clatter.
    Heron { moment: u8, detail: u8 },
    /// Boss hunt moment (see `boss_scent.rs`); `moment` 0 boss
    /// shaken (`detail` 1 = lost in flora, 0 = lost sight), 1
    /// trail reacquired (`detail` = shake count tier), 2 a
    /// searching boss sweeping close (`detail` = closeness tier
    /// 0..=3, heartbeat quickens), 3 exposed while the boss
    /// searches (`detail` = exposed-budget tier). Relief
    /// exhale, one honest alarm sting, and a heartbeat you can
    /// hide by.
    BossHunt { moment: u8, detail: u8 },
    /// Tempo tier crossed (see `tempo.rs`); `tier` 1..=4
    /// (Brisk..Terminal). A metronome tick that climbs: each
    /// tier is the same two notes a step faster and higher, so
    /// the quickening is heard as quickening.
    TempoShift { tier: u8 },
}

impl AudioEvent {
    /// Short stable name, for logs and the soundtrack example.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Eat { .. } => "eat",
            Self::BonusEat => "bonus-eat",
            Self::Hurt => "hurt",
            Self::PowerUp => "power-up",
            Self::OfferBanked => "offer-banked",
            Self::OfferOpened => "offer-opened",
            Self::LevelUp => "level-up",
            Self::Died => "died",
            Self::GameOver => "game-over",
            Self::Victory => "victory",
            Self::UiMove => "ui-move",
            Self::UiSelect => "ui-select",
            Self::UiBack => "ui-back",
            Self::Shoot => "shoot",
            Self::Explosion => "explosion",
            Self::ArenaShift => "arena-shift",
            Self::GhostSplit { .. } => "ghost-split",
            Self::ContractComplete { .. } => "contract-complete",
            Self::ContractFailed => "contract-failed",
            Self::RivalEnter => "rival-enter",
            Self::RivalSteal => "rival-steal",
            Self::RivalDown => "rival-down",
            Self::ExpeditionNode { .. } => "expedition-node",
            Self::ExpeditionRelic => "expedition-relic",
            Self::ReplayHighlight => "replay-highlight",
            Self::SeedLocked => "seed-locked",
            Self::LessonStart => "lesson-start",
            Self::LessonComplete { .. } => "lesson-complete",
            Self::BiomeShift { .. } => "biome-shift",
            Self::BiomeTile { .. } => "biome-tile",
            Self::DangerWarning { .. } => "danger-warning",
            Self::NearMiss { .. } => "near-miss",
            Self::MomentumTier { .. } => "momentum-tier",
            Self::MomentumExhausted => "momentum-exhausted",
            Self::MomentumRecovered => "momentum-recovered",
            Self::Forage { .. } => "forage",
            Self::Remnant { .. } => "remnant",
            Self::Coilcraft { .. } => "coilcraft",
            Self::DecisionDeck { .. } => "decision-deck",
            Self::HudFocus { .. } => "hud-focus",
            Self::Wayfinder { .. } => "wayfinder",
            Self::Reflex { .. } => "reflex",
            Self::Territory { .. } => "territory",
            Self::Hunt { .. } => "hunt",
            Self::Season { .. } => "season",
            Self::Digestion { .. } => "digestion",
            Self::Calm { .. } => "calm",
            Self::Shadow { .. } => "shadow",
            Self::Conductor { .. } => "conductor",
            Self::Serpent { .. } => "serpent",
            Self::Chronicle { .. } => "chronicle",
            Self::Scent { .. } => "scent",
            Self::Terrain { .. } => "terrain",
            Self::Water { .. } => "water",
            Self::Flora { .. } => "flora",
            Self::Wind { .. } => "wind",
            Self::Thermal { .. } => "thermal",
            Self::Echo { .. } => "echo",
            Self::Decay { .. } => "decay",
            Self::Fire { .. } => "fire",
            Self::Mycelium { .. } => "mycelium",
            Self::Pollinator { .. } => "pollinator",
            Self::Aviary { .. } => "aviary",
            Self::Burrow { .. } => "burrow",
            Self::Dew { .. } => "dew",
            Self::Firefly { .. } => "firefly",
            Self::Tide { .. } => "tide",
            Self::Butterfly { .. } => "butterfly",
            Self::Frog { .. } => "frog",
            Self::Dragonfly { .. } => "dragonfly",
            Self::Snail { .. } => "snail",
            Self::Hedgehog { .. } => "hedgehog",
            Self::Raccoon { .. } => "raccoon",
            Self::Skunk { .. } => "skunk",
            Self::Opossum { .. } => "opossum",
            Self::Porcupine { .. } => "porcupine",
            Self::Armadillo { .. } => "armadillo",
            Self::Platypus { .. } => "platypus",
            Self::Pangolin { .. } => "pangolin",
            Self::Chameleon { .. } => "chameleon",
            Self::Axolotl { .. } => "axolotl",
            Self::Capybara { .. } => "capybara",
            Self::Meerkat { .. } => "meerkat",
            Self::Kangaroo { .. } => "kangaroo",
            Self::Wombat { .. } => "wombat",
            Self::Echidna { .. } => "echidna",
            Self::Koala { .. } => "koala",
            Self::Bilby { .. } => "bilby",
            Self::Quokka { .. } => "quokka",
            Self::SugarGlider { .. } => "sugar_glider",
            Self::Devil { .. } => "devil",
            Self::Numbat { .. } => "numbat",
            Self::Quoll { .. } => "quoll",
            Self::Bandicoot { .. } => "bandicoot",
            Self::Cricket { .. } => "cricket",
            Self::Owl { .. } => "owl",
            Self::Deer { .. } => "deer",
            Self::Fox { .. } => "fox",
            Self::Rabbit { .. } => "rabbit",
            Self::Trophic { .. } => "trophic",
            Self::Frost { .. } => "frost",
            Self::Beaver { .. } => "beaver",
            Self::Aurora { .. } => "aurora",
            Self::Badger { .. } => "badger",
            Self::Bat { .. } => "bat",
            Self::Otter { .. } => "otter",
            Self::Wolf { .. } => "wolf",
            Self::Lynx { .. } => "lynx",
            Self::Bear { .. } => "bear",
            Self::Squirrel { .. } => "squirrel",
            Self::Mole { .. } => "mole",
            Self::Crane { .. } => "crane",
            Self::Weasel { .. } => "weasel",
            Self::Boar { .. } => "boar",
            Self::Ant { .. } => "ant",
            Self::Heron { .. } => "heron",
            Self::BossHunt { .. } => "boss-hunt",
            Self::TempoShift { .. } => "tempo-shift",
        }
    }

    /// Render this event to stereo PCM.
    #[must_use]
    pub fn render(self) -> PcmBuffer {
        render_notes(&self.notes(), 0.0)
    }

    /// The note phrase behind the event. Exposed so tests (and curious
    /// players) can inspect the composition without rendering audio.
    #[must_use]
    #[expect(clippy::too_many_lines, reason = "one phrase per event, kept together")]
    pub fn notes(self) -> Vec<Note> {
        match self {
            Self::Eat { combo } => eat_notes(combo),
            Self::BonusEat => arpeggio(&[76.0, 81.0, 88.0, 93.0], 0.07, Waveform::Triangle, 0.5),
            Self::Hurt => vec![
                Note::new(0.0, 0.16, 55.0, Waveform::Sawtooth)
                    .gliding_to(46.0)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.55),
                Note::new(0.0, 0.08, 72.0, Waveform::Noise)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.25),
            ],
            Self::PowerUp => arpeggio(&[64.0, 71.0, 76.0, 83.0, 88.0], 0.06, Waveform::Square, 0.32),
            Self::OfferBanked => vec![
                Note::new(0.0, 0.22, 88.0, Waveform::Sine)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.4)
                    .with_pan(-0.3),
                Note::new(0.09, 0.3, 93.0, Waveform::Sine)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.4)
                    .with_pan(0.3),
            ],
            Self::OfferOpened => arpeggio(&[69.0, 76.0, 81.0], 0.08, Waveform::Triangle, 0.45),
            Self::LevelUp => {
                let mut notes = arpeggio(&[60.0, 64.0, 67.0, 72.0, 76.0, 79.0], 0.09, Waveform::Triangle, 0.5);
                notes.push(
                    Note::new(0.54, 0.5, 84.0, Waveform::Sine)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.45),
                );
                notes.push(
                    Note::new(0.54, 0.5, 79.0, Waveform::Sine)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.3),
                );
                notes
            }
            Self::Died => vec![
                Note::new(0.0, 0.55, 67.0, Waveform::Triangle)
                    .gliding_to(43.0)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.6),
                Note::new(0.0, 0.25, 60.0, Waveform::Noise)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.3),
            ],
            Self::GameOver => {
                let mut notes = Vec::new();
                for (i, midi) in [64.0, 62.0, 60.0, 55.0].iter().enumerate() {
                    #[expect(clippy::cast_precision_loss, reason = "tiny index")]
                    let start = i as f32 * 0.24;
                    notes.push(
                        Note::new(start, 0.34, *midi, Waveform::Triangle)
                            .with_envelope(Envelope::PAD)
                            .with_gain(0.5),
                    );
                }
                notes.push(
                    Note::new(0.96, 0.9, 43.0, Waveform::Sine)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.55),
                );
                notes
            }
            Self::Victory => {
                let mut notes = arpeggio(&[72.0, 76.0, 79.0, 84.0], 0.12, Waveform::Triangle, 0.5);
                for midi in [72.0, 79.0, 84.0, 88.0] {
                    notes.push(
                        Note::new(0.5, 0.8, midi, Waveform::Sine)
                            .with_envelope(Envelope::PAD)
                            .with_gain(0.32),
                    );
                }
                notes
            }
            Self::UiMove => vec![
                Note::new(0.0, 0.05, 81.0, Waveform::Sine)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.22),
            ],
            Self::UiSelect => arpeggio(&[76.0, 83.0], 0.06, Waveform::Triangle, 0.4),
            Self::UiBack => arpeggio(&[71.0, 64.0], 0.06, Waveform::Triangle, 0.35),
            Self::Shoot => vec![
                Note::new(0.0, 0.12, 96.0, Waveform::Square)
                    .gliding_to(72.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.2),
            ],
            Self::ArenaShift => arena_shift_notes(),
            Self::GhostSplit { delta_ticks } => ghost_split_notes(delta_ticks),
            Self::ContractComplete { streak } => contract_complete_notes(streak),
            Self::ContractFailed => vec![
                Note::new(0.0, 0.22, 69.0, Waveform::Triangle)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.35),
                Note::new(0.14, 0.34, 64.0, Waveform::Triangle)
                    .gliding_to(62.0)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.3),
            ],
            Self::RivalEnter => arpeggio(&[57.0, 64.0, 69.0], 0.08, Waveform::Sawtooth, 0.32),
            Self::RivalSteal => vec![
                Note::new(0.0, 0.12, 88.0, Waveform::Square)
                    .gliding_to(76.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.3)
                    .with_pan(0.4),
                Note::new(0.09, 0.16, 71.0, Waveform::Square)
                    .gliding_to(64.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.26)
                    .with_pan(0.4),
            ],
            Self::RivalDown => arpeggio(&[76.0, 81.0, 88.0, 93.0], 0.06, Waveform::Triangle, 0.42),
            Self::ExpeditionNode { depth } => {
                // A route fanfare whose root climbs with depth: the
                // deeper the node, the brighter the arrival.
                #[expect(clippy::cast_precision_loss, reason = "depth is 0..=8")]
                let root = (depth.min(8) as f32).mul_add(1.5, 64.0);
                let mut notes = arpeggio(
                    &[root, root + 7.0, root + 12.0, root + 16.0],
                    0.09,
                    Waveform::Triangle,
                    0.45,
                );
                notes.push(
                    Note::new(0.36, 0.45, root + 19.0, Waveform::Sine)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.35),
                );
                notes
            }
            Self::ExpeditionRelic => arpeggio(&[83.0, 88.0, 95.0, 100.0], 0.11, Waveform::Sine, 0.4),
            // A projector-room chime: two soft ticks and a warm third.
            Self::ReplayHighlight => arpeggio(&[72.0, 79.0, 84.0], 0.09, Waveform::Sine, 0.38),
            Self::SeedLocked => arpeggio(&[64.0, 71.0, 76.0, 83.0], 0.06, Waveform::Triangle, 0.42),
            Self::LessonStart => arpeggio(&[72.0, 76.0, 79.0], 0.07, Waveform::Triangle, 0.4),
            Self::LessonComplete { stars } => {
                let root = f32::from(stars.min(3)).mul_add(4.0, 72.0);
                let mut notes =
                    arpeggio(&[root, root + 4.0, root + 7.0, root + 12.0], 0.08, Waveform::Triangle, 0.5);
                notes.push(
                    Note::new(0.34, 0.6, root + 16.0, Waveform::Sine)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.4),
                );
                notes
            }
            Self::BiomeShift { index } => biome_shift_notes(index),
            Self::BiomeTile { index } => biome_tile_notes(index),
            Self::DangerWarning { severity } => danger_warning_notes(severity),
            Self::NearMiss { streak } => near_miss_notes(streak),
            Self::MomentumTier { tier } => momentum_tier_notes(tier),
            Self::MomentumExhausted => vec![
                Note::new(0.0, 0.4, 64.0, Waveform::Sawtooth)
                    .gliding_to(45.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.4),
                Note::new(0.05, 0.3, 88.0, Waveform::Noise)
                    .gliding_to(58.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.22),
            ],
            Self::MomentumRecovered => {
                arpeggio(&[72.0, 79.0], 0.07, Waveform::Sine, 0.32)
            }
            Self::Forage { stage } => forage_notes(stage),
            Self::Remnant { kind, legacy } => remnant_notes(kind, legacy),
            Self::Coilcraft { ability, success } => coilcraft_notes(ability, success),
            Self::DecisionDeck { tier } => decision_deck_notes(tier),
            Self::HudFocus { mode } => hud_focus_notes(mode),
            Self::Wayfinder { moment, detail } => wayfinder_notes(moment, detail),
            Self::Reflex { moment, detail } => reflex_notes(moment, detail),
            Self::Territory { moment, detail } => territory_notes(moment, detail),
            Self::Hunt { moment, detail } => hunt_notes(moment, detail),
            Self::Season { moment, detail } => season_notes(moment, detail),
            Self::Digestion { moment, detail } => digestion_notes(moment, detail),
            Self::Calm { mode } => calm_notes(mode),
            Self::Shadow { moment, detail } => shadow_notes(moment, detail),
            Self::Conductor { moment, detail } => conductor_notes(moment, detail),
            Self::Serpent { moment, detail } => serpent_notes(moment, detail),
            Self::Chronicle { moment, detail } => chronicle_notes(moment, detail),
            Self::Scent { moment, detail } => scent_notes(moment, detail),
            Self::Terrain { moment, detail } => terrain_notes(moment, detail),
            Self::Water { moment, detail } => water_notes(moment, detail),
            Self::Flora { moment, detail } => flora_notes(moment, detail),
            Self::Wind { moment, detail } => wind_notes(moment, detail),
            Self::Thermal { moment, detail } => thermal_notes(moment, detail),
            Self::Echo { moment, detail } => echo_notes(moment, detail),
            Self::Decay { moment, detail } => decay_notes(moment, detail),
            Self::Fire { moment, detail } => fire_notes(moment, detail),
            Self::Mycelium { moment, detail } => mycelium_notes(moment, detail),
            Self::Pollinator { moment, detail } => {
                pollinator_notes(moment, detail)
            },
            Self::Aviary { moment, detail } => {
                aviary_notes(moment, detail)
            },
            Self::Burrow { moment, detail } => {
                burrow_notes(moment, detail)
            },
            Self::Dew { moment, detail } => {
                dew_notes(moment, detail)
            },
            Self::Firefly { moment, detail } => {
                firefly_notes(moment, detail)
            },
            Self::Tide { moment, detail } => {
                tide_notes(moment, detail)
            },
            Self::Butterfly { moment, detail } => {
                butterfly_notes(moment, detail)
            },
            Self::Frog { moment, detail } => {
                frog_notes(moment, detail)
            },
            Self::Dragonfly { moment, detail } => {
                dragonfly_notes(moment, detail)
            },
            Self::Snail { moment, detail } => {
                snail_notes(moment, detail)
            },
            Self::Hedgehog { moment, detail } => {
                hedgehog_notes(moment, detail)
            },
            Self::Raccoon { moment, detail } => {
                raccoon_notes(moment, detail)
            },
            Self::Skunk { moment, detail } => {
                skunk_notes(moment, detail)
            },
            Self::Opossum { moment, detail } => {
                opossum_notes(moment, detail)
            },
            Self::Porcupine { moment, detail } => {
                porcupine_notes(moment, detail)
            },
            Self::Armadillo { moment, detail } => {
                armadillo_notes(moment, detail)
            },
            Self::Platypus { moment, detail } => {
                platypus_notes(moment, detail)
            },
            Self::Pangolin { moment, detail } => {
                pangolin_notes(moment, detail)
            },
            Self::Chameleon { moment, detail } => {
                chameleon_notes(moment, detail)
            },
            Self::Axolotl { moment, detail } => {
                axolotl_notes(moment, detail)
            },
            Self::Capybara { moment, detail } => {
                capybara_notes(moment, detail)
            },
            Self::Meerkat { moment, detail } => {
                meerkat_notes(moment, detail)
            },
            Self::Kangaroo { moment, detail } => {
                kangaroo_notes(moment, detail)
            },
            Self::Wombat { moment, detail } => {
                wombat_notes(moment, detail)
            },
            Self::Echidna { moment, detail } => {
                echidna_notes(moment, detail)
            },
            Self::Koala { moment, detail } => {
                koala_notes(moment, detail)
            },
            Self::Bilby { moment, detail } => {
                bilby_notes(moment, detail)
            },
            Self::Quokka { moment, detail } => {
                quokka_notes(moment, detail)
            },
            Self::SugarGlider { moment, detail } => {
                sugar_glider_notes(moment, detail)
            },
            Self::Devil { moment, detail } => {
                devil_notes(moment, detail)
            },
            Self::Numbat { moment, detail } => {
                numbat_notes(moment, detail)
            },
            Self::Quoll { moment, detail } => {
                quoll_notes(moment, detail)
            },
            Self::Bandicoot { moment, detail } => {
                bandicoot_notes(moment, detail)
            },
            Self::Cricket { moment, detail } => {
                cricket_notes(moment, detail)
            },
            Self::Owl { moment, detail } => {
                owl_notes(moment, detail)
            },
            Self::Deer { moment, detail } => {
                deer_notes(moment, detail)
            },
            Self::Fox { moment, detail } => {
                fox_notes(moment, detail)
            },
            Self::Rabbit { moment, detail } => {
                rabbit_notes(moment, detail)
            },
            Self::Trophic { moment, detail } => {
                trophic_notes(moment, detail)
            },
            Self::Frost { moment, detail } => {
                frost_notes(moment, detail)
            },
            Self::Beaver { moment, detail } => {
                beaver_notes(moment, detail)
            },
            Self::Aurora { moment, detail } => {
                aurora_notes(moment, detail)
            },
            Self::Badger { moment, detail } => {
                badger_notes(moment, detail)
            },
            Self::Bat { moment, detail } => {
                bat_notes(moment, detail)
            },
            Self::Otter { moment, detail } => {
                otter_notes(moment, detail)
            },
            Self::Wolf { moment, detail } => {
                wolf_notes(moment, detail)
            },
            Self::Lynx { moment, detail } => {
                lynx_notes(moment, detail)
            },
            Self::Bear { moment, detail } => {
                bear_notes(moment, detail)
            },
            Self::Squirrel { moment, detail } => {
                squirrel_notes(moment, detail)
            },
            Self::Mole { moment, detail } => {
                mole_notes(moment, detail)
            },
            Self::Crane { moment, detail } => {
                crane_notes(moment, detail)
            },
            Self::Weasel { moment, detail } => {
                weasel_notes(moment, detail)
            },
            Self::Boar { moment, detail } => {
                boar_notes(moment, detail)
            },
            Self::Ant { moment, detail } => {
                ant_notes(moment, detail)
            },
            Self::Heron { moment, detail } => {
                heron_notes(moment, detail)
            },
            Self::BossHunt { moment, detail } => {
                boss_hunt_notes(moment, detail)
            },
            Self::TempoShift { tier } => tempo_shift_notes(tier),
            Self::Explosion => vec![
                Note::new(0.0, 0.5, 36.0, Waveform::Noise)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.8),
                Note::new(0.0, 0.45, 41.0, Waveform::Sine)
                    .gliding_to(29.0)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.7),
            ],
        }
    }
}

/// Pentatonic ladder the eat blip climbs as the combo grows, wrapping
/// into the next octave. Eating fast literally sounds like ascending.
const PENTATONIC: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];

fn eat_notes(combo: u32) -> Vec<Note> {
    let step = combo.min(24);
    let octave = f32::from(u8::try_from(step / 5).unwrap_or(4)) * 12.0;
    let degree = PENTATONIC[(step % 5) as usize];
    let midi = 72.0 + octave + degree;
    vec![
        Note::new(0.0, 0.11, midi, Waveform::Triangle)
            .gliding_to(midi + 5.0)
            .with_envelope(Envelope::PLUCK)
            .with_gain(0.55),
        Note::new(0.0, 0.07, midi + 12.0, Waveform::Sine)
            .with_envelope(Envelope::BLIP)
            .with_gain(0.18),
    ]
}

fn arpeggio(pitches: &[f32], step_seconds: f32, waveform: Waveform, gain: f32) -> Vec<Note> {
    pitches
        .iter()
        .enumerate()
        .map(|(i, midi)| {
            #[expect(clippy::cast_precision_loss, reason = "tiny index")]
            let start = i as f32 * step_seconds;
            // Alternate slight panning so arpeggios move in stereo.
            let pan = if i % 2 == 0 { -0.25 } else { 0.25 };
            Note::new(start, step_seconds * 2.2, *midi, waveform)
                .with_envelope(Envelope::PLUCK)
                .with_gain(gain)
                .with_pan(pan)
        })
        .collect()
}

/// Stone grinding up: low saw glide + noise rumble + warning chime.
/// Ghost split: a spectral two-note figure, rising when the player
/// reached the food before their ghost, falling when behind. The
/// interval widens with the split, capped at an octave.
fn ghost_split_notes(delta_ticks: i32) -> Vec<Note> {
    let steps = (delta_ticks.unsigned_abs() / 10).min(12);
    #[expect(clippy::cast_precision_loss, reason = "steps capped at 12")]
    let interval = steps as f32;
    let (from, to) = if delta_ticks >= 0 {
        (84.0, 84.0 + interval)
    } else {
        (84.0, 84.0 - interval)
    };
    vec![
        Note::new(0.0, 0.18, from, Waveform::Sine)
            .with_envelope(Envelope::PLUCK)
            .with_gain(0.35)
            .with_pan(-0.2),
        Note::new(0.07, 0.22, to, Waveform::Sine)
            .with_envelope(Envelope::PLUCK)
            .with_gain(0.35)
            .with_pan(0.2),
    ]
}

fn arena_shift_notes() -> Vec<Note> {
    vec![
        Note::new(0.0, 0.45, 43.0, Waveform::Sawtooth)
            .gliding_to(55.0)
            .with_envelope(Envelope::BASS)
            .with_gain(0.5),
        Note::new(0.0, 0.4, 36.0, Waveform::Noise)
            .with_envelope(Envelope::BASS)
            .with_gain(0.3),
        Note::new(0.05, 0.3, 79.0, Waveform::Triangle)
            .with_envelope(Envelope::PLUCK)
            .with_gain(0.35),
        Note::new(0.2, 0.35, 86.0, Waveform::Triangle)
            .with_envelope(Envelope::PLUCK)
            .with_gain(0.35),
    ]
}

/// Contract fanfare: a coin-bright arpeggio whose root climbs with the
/// completion streak (capped), capped by a held shimmer note.
fn contract_complete_notes(streak: u32) -> Vec<Note> {
    let lift = f32::from(u8::try_from(streak.min(8)).unwrap_or(8)) * 2.0;
    let mut notes = arpeggio(
        &[72.0 + lift, 76.0 + lift, 79.0 + lift, 84.0 + lift],
        0.07,
        Waveform::Square,
        0.3,
    );
    notes.push(
        Note::new(0.3, 0.45, 88.0 + lift, Waveform::Sine)
            .with_envelope(Envelope::PAD)
            .with_gain(0.35),
    );
    notes
}

/// Each biome has a root note; migration is a slow pad swell from
/// the old place's root to the new one's, so you hear the world
/// change before the banner finishes.
fn biome_root(index: u8) -> f32 {
    // Meadow C, Frostfall E, Ember G, Abyss A(low), Crystal D(high).
    [60.0, 64.0, 67.0, 57.0, 74.0][usize::from(index.min(4))]
}

fn biome_shift_notes(index: u8) -> Vec<Note> {
    let root = biome_root(index);
    let mut notes = arpeggio(
        &[root, root + 7.0, root + 12.0, root + 16.0],
        0.14,
        Waveform::Sine,
        0.42,
    );
    notes.push(
        Note::new(0.56, 0.8, root + 19.0, Waveform::Triangle)
            .with_envelope(Envelope::PAD)
            .with_gain(0.38),
    );
    notes.push(
        Note::new(0.0, 0.9, root - 12.0, Waveform::Sine)
            .with_envelope(Envelope::PAD)
            .with_gain(0.3),
    );
    notes
}

fn biome_tile_notes(index: u8) -> Vec<Note> {
    let root = biome_root(index) + 24.0;
    arpeggio(&[root, root + 7.0], 0.06, Waveform::Sine, 0.36)
}

/// Danger heartbeat: two low thumps, faster and higher as severity
/// climbs, with a dissonant edge at Critical and above.
fn danger_warning_notes(severity: u8) -> Vec<Note> {
    let sev = f32::from(severity.min(4));
    let root = sev.mul_add(3.0, 41.0);
    let gap = sev.mul_add(-0.03, 0.22);
    let mut notes = vec![
        Note::new(0.0, 0.16, root, Waveform::Sine)
            .gliding_to(root - 5.0)
            .with_envelope(Envelope::BASS)
            .with_gain(0.65),
        Note::new(gap, 0.14, root + 2.0, Waveform::Sine)
            .gliding_to(root - 3.0)
            .with_envelope(Envelope::BASS)
            .with_gain(0.55),
    ];
    if severity >= 3 {
        notes.push(
            Note::new(0.0, 0.3, root + 18.0, Waveform::Sawtooth)
                .gliding_to(root + 17.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.18),
        );
    }
    notes
}

/// Graze whoosh: filtered-noise sweep up, pitch climbing with the
/// streak; streak 0 is the pocket-escape exhale (falling, warm).
fn near_miss_notes(streak: u32) -> Vec<Note> {
    if streak == 0 {
        return vec![
            Note::new(0.0, 0.35, 72.0, Waveform::Triangle)
                .gliding_to(84.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.4),
            Note::new(0.0, 0.3, 96.0, Waveform::Noise)
                .gliding_to(72.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.2),
        ];
    }
    #[expect(clippy::cast_precision_loss, reason = "streak capped for pitch")]
    let lift = streak.min(8) as f32 * 2.0;
    vec![
        Note::new(0.0, 0.18, 76.0 + lift, Waveform::Noise)
            .gliding_to(96.0 + lift)
            .with_envelope(Envelope::BLIP)
            .with_gain(0.35),
        Note::new(0.04, 0.16, 88.0 + lift, Waveform::Sine)
            .gliding_to(100.0 + lift)
            .with_envelope(Envelope::PLUCK)
            .with_gain(0.3),
    ]
}

/// Remnant reclaim: a soft minor arpeggio that resolves upward —
/// coming back to yourself. The heart is lowest and warmest; a
/// completed legacy rings a bell over the top.
fn remnant_notes(kind: u8, legacy: bool) -> Vec<Note> {
    let root = match kind {
        0 => 57.0,
        1 => 64.0,
        _ => 69.0,
    };
    let mut notes = arpeggio(
        &[root, root + 3.0, root + 7.0, root + 12.0],
        0.06,
        Waveform::Sine,
        0.38,
    );
    if legacy {
        notes.push(
            Note::new(0.22, 0.5, 88.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.34),
        );
        notes.push(
            Note::new(0.22, 0.5, 76.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.26),
        );
    }
    notes
}

/// Forage pluck: a soft triangle arpeggio that climbs with
/// ripeness; golden rings a high sparkle, rotten sours downward.
fn forage_notes(stage: u8) -> Vec<Note> {
    match stage {
        0 => arpeggio(&[67.0, 72.0], 0.06, Waveform::Triangle, 0.3),
        1 => arpeggio(&[72.0, 76.0, 79.0], 0.055, Waveform::Triangle, 0.36),
        2 => {
            let mut notes =
                arpeggio(&[79.0, 84.0, 88.0, 91.0], 0.05, Waveform::Triangle, 0.42);
            notes.push(
                Note::new(0.18, 0.35, 103.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.3),
            );
            notes
        }
        _ => vec![
            Note::new(0.0, 0.3, 58.0, Waveform::Sawtooth)
                .gliding_to(47.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.36),
            Note::new(0.04, 0.18, 64.0, Waveform::Square)
                .gliding_to(55.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.2),
        ],
    }
}

/// Momentum riser: a climbing arpeggio whose root and pace lift
/// with the tier, capped by a noise whoosh at Overdrive.
fn momentum_tier_notes(tier: u8) -> Vec<Note> {
    let lift = f32::from(tier.min(2)) * 7.0;
    let step = if tier >= 2 { 0.045 } else { 0.065 };
    let mut notes = arpeggio(
        &[69.0 + lift, 76.0 + lift, 81.0 + lift, 88.0 + lift],
        step,
        Waveform::Square,
        0.3,
    );
    if tier >= 2 {
        notes.push(
            Note::new(0.0, 0.3, 92.0, Waveform::Noise)
                .gliding_to(112.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.28),
        );
    }
    notes
}

/// Coilcraft casts: guard is a low armoured hum resolving up, lash is
/// a whip-crack noise snap over a falling tone, shed is a soft skin
/// shimmer sliding down. A refused cast is one dull thud — the verb
/// you cannot afford must sound different from the one you can.
fn coilcraft_notes(ability: u8, success: bool) -> Vec<Note> {
    if !success {
        return vec![
            Note::new(0.0, 0.12, 45.0, Waveform::Sine)
                .with_envelope(Envelope::BASS)
                .with_gain(0.35),
        ];
    }
    match ability {
        0 => {
            let mut notes = arpeggio(&[57.0, 64.0, 69.0], 0.06, Waveform::Triangle, 0.45);
            notes.push(
                Note::new(0.18, 0.5, 76.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.3),
            );
            notes
        },
        1 => vec![
            Note::new(0.0, 0.07, 96.0, Waveform::Noise)
                .gliding_to(60.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.5),
            Note::new(0.02, 0.16, 81.0, Waveform::Sawtooth)
                .gliding_to(52.0)
                .with_envelope(Envelope::PLUCK)
                .with_gain(0.4),
        ],
        _ => vec![
            Note::new(0.0, 0.35, 88.0, Waveform::Sine)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.32),
            Note::new(0.08, 0.3, 95.0, Waveform::Triangle)
                .gliding_to(71.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.2),
        ],
    }
}

/// Decision Deck moments: the phrase climbs with the card's value —
/// Fresh is a tempo tick, Golden the jackpot fanfare — and sours when
/// the window closes (Stale) or the hand overflows (liquidation).
fn decision_deck_notes(tier: u8) -> Vec<Note> {
    match tier {
        0 => arpeggio(&[76.0, 81.0], 0.06, Waveform::Triangle, 0.4),
        1 => arpeggio(&[72.0, 79.0, 84.0], 0.07, Waveform::Triangle, 0.42),
        2 => {
            let mut notes =
                arpeggio(&[72.0, 76.0, 79.0, 84.0, 88.0], 0.07, Waveform::Triangle, 0.45);
            notes.push(
                Note::new(0.35, 0.45, 91.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.4),
            );
            notes
        }
        3 => vec![
            Note::new(0.0, 0.2, 70.0, Waveform::Triangle)
                .gliding_to(63.0)
                .with_envelope(Envelope::PLUCK)
                .with_gain(0.35),
            Note::new(0.12, 0.28, 63.0, Waveform::Triangle)
                .gliding_to(58.0)
                .with_envelope(Envelope::PLUCK)
                .with_gain(0.3),
        ],
        4 => arpeggio(&[88.0, 84.0, 79.0], 0.05, Waveform::Square, 0.25),
        _ => vec![
            Note::new(0.0, 0.3, 79.0, Waveform::Sine)
                .with_envelope(Envelope::PLUCK)
                .with_gain(0.32)
                .with_pan(-0.25),
            Note::new(0.14, 0.36, 86.0, Waveform::Sine)
                .with_envelope(Envelope::PLUCK)
                .with_gain(0.32)
                .with_pan(0.25),
        ],
    }
}

/// Focus HUD mode cycles: Focus is a lens resolving upward, Full
/// opens into a wide chord, Minimal strips down to a single tick —
/// you can hear how much strip you just asked for.
fn hud_focus_notes(mode: u8) -> Vec<Note> {
    match mode {
        0 => arpeggio(&[69.0, 76.0, 81.0], 0.06, Waveform::Triangle, 0.38),
        1 => {
            let mut notes = arpeggio(&[64.0, 69.0, 76.0, 81.0, 88.0], 0.05, Waveform::Triangle, 0.36);
            notes.push(
                Note::new(0.25, 0.4, 93.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.3),
            );
            notes
        }
        _ => vec![
            Note::new(0.0, 0.14, 81.0, Waveform::Sine)
                .with_envelope(Envelope::PLUCK)
                .with_gain(0.3),
        ],
    }
}
/// Wayfinder moments: cycling the preference is a compass needle
/// settling (the phrase narrows as the preference does, down to one
/// soft tick for Off), a Trailblazer bonus is a route fanfare that
/// climbs with flow, rival-closer is a two-note warning stab, and a
/// blocked route is a dull knock against the wall.
fn wayfinder_notes(moment: u8, detail: u8) -> Vec<Note> {
    match moment {
        0 => match detail {
            4 => vec![
                Note::new(0.0, 0.14, 69.0, Waveform::Sine)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.28),
            ],
            0 => arpeggio(&[72.0, 79.0, 84.0, 88.0], 0.05, Waveform::Triangle, 0.36),
            _ => {
                let root = f32::from(detail.min(3)).mul_add(2.0, 72.0);
                arpeggio(&[root, root + 7.0, root + 12.0], 0.05, Waveform::Triangle, 0.36)
            }
        },
        1 => {
            let root = f32::from(detail.min(24)).mul_add(0.5, 72.0);
            let mut notes = arpeggio(
                &[root, root + 4.0, root + 7.0, root + 12.0],
                0.06,
                Waveform::Triangle,
                0.45,
            );
            notes.push(
                Note::new(0.24, 0.4, root + 16.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.35),
            );
            notes
        }
        2 => vec![
            Note::new(0.0, 0.12, 84.0, Waveform::Square)
                .gliding_to(79.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.3)
                .with_pan(0.35),
            Note::new(0.1, 0.16, 84.0, Waveform::Square)
                .gliding_to(76.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.3)
                .with_pan(0.35),
        ],
        _ => vec![
            Note::new(0.0, 0.18, 52.0, Waveform::Triangle)
                .gliding_to(47.0)
                .with_envelope(Envelope::PLUCK)
                .with_gain(0.4),
            Note::new(0.08, 0.12, 64.0, Waveform::Noise)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.18),
        ],
    }
}
/// Reflex moments: arming is a capacitor charging up (disarming
/// lets it sigh back down), a dodge is a fast electric zip whose
/// pitch climbs with the chain, meter-full is a bright ready
/// chime, and a missed fatal cell is a dull short-circuit buzz —
/// lowest when there was simply no safe turn.
fn reflex_notes(moment: u8, detail: u8) -> Vec<Note> {
    match moment {
        0 => {
            if detail > 0 {
                vec![
                    Note::new(0.0, 0.16, 76.0, Waveform::Square)
                        .gliding_to(93.0)
                        .with_envelope(Envelope::BLIP)
                        .with_gain(0.26),
                    Note::new(0.1, 0.14, 100.0, Waveform::Sine)
                        .with_envelope(Envelope::PLUCK)
                        .with_gain(0.3),
                ]
            } else {
                vec![
                    Note::new(0.0, 0.2, 88.0, Waveform::Square)
                        .gliding_to(69.0)
                        .with_envelope(Envelope::BLIP)
                        .with_gain(0.22),
                ]
            }
        }
        1 => {
            let root = f32::from(detail.min(12)).mul_add(1.5, 84.0);
            vec![
                Note::new(0.0, 0.12, root, Waveform::Square)
                    .gliding_to(root + 12.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.34)
                    .with_pan(-0.3),
                Note::new(0.05, 0.14, root + 7.0, Waveform::Square)
                    .gliding_to(root + 19.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.3)
                    .with_pan(0.3),
                Note::new(0.12, 0.22, root + 24.0, Waveform::Sine)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.36),
            ]
        }
        2 => arpeggio(&[88.0, 95.0, 100.0], 0.05, Waveform::Sine, 0.36),
        _ => {
            let root = f32::from(detail.min(2)).mul_add(-5.0, 58.0);
            vec![
                Note::new(0.0, 0.16, root, Waveform::Sawtooth)
                    .gliding_to(root - 9.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.3),
                Note::new(0.0, 0.08, root + 24.0, Waveform::Noise)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.16),
            ]
        }
    }
}

/// Territory moments: showing the overlay is a brush sweeping
/// up (hiding lets it sigh back down), an enclosure is a stamp
/// landing — a low thump under a rising claim arpeggio that
/// climbs with the size tier — and a coverage milestone is a
/// banner fanfare whose root climbs with the percent held.
fn territory_notes(moment: u8, detail: u8) -> Vec<Note> {
    match moment {
        0 => {
            if detail > 0 {
                vec![
                    Note::new(0.0, 0.18, 64.0, Waveform::Sine)
                        .gliding_to(79.0)
                        .with_envelope(Envelope::BLIP)
                        .with_gain(0.26),
                    Note::new(0.08, 0.16, 86.0, Waveform::Triangle)
                        .with_envelope(Envelope::PLUCK)
                        .with_gain(0.3),
                ]
            } else {
                vec![
                    Note::new(0.0, 0.2, 79.0, Waveform::Sine)
                        .gliding_to(62.0)
                        .with_envelope(Envelope::BLIP)
                        .with_gain(0.22),
                ]
            }
        }
        1 => {
            let root = f32::from(detail.min(12)).mul_add(1.0, 67.0);
            let mut notes = vec![
                Note::new(0.0, 0.22, 43.0, Waveform::Sine)
                    .gliding_to(36.0)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.42),
            ];
            notes.extend(arpeggio(
                &[root, root + 7.0, root + 12.0, root + 19.0],
                0.055,
                Waveform::Triangle,
                0.34,
            ));
            notes
        }
        _ => {
            let root = (f32::from(detail.min(100)) / 100.0).mul_add(12.0, 69.0);
            arpeggio(
                &[root, root + 4.0, root + 7.0, root + 12.0, root + 16.0],
                0.07,
                Waveform::Sine,
                0.36,
            )
        }
    }
}

/// Hunt moments: showing markers is a soft scent chime (hiding
/// lets it sigh down), a bolt is a startled scurry of short
/// descending chirps, winded is a panting two-note wheeze, and a
/// catch is a pounce — a low thump under a rising feast arpeggio
/// that climbs with the species.
/// The hunt, heard: shaking a boss exhales downward, being
/// found stings upward, a searching boss nearby is a heartbeat
/// that quickens as it closes, and standing exposed while it
/// searches ticks like a budget running out.
fn boss_hunt_notes(moment: u8, detail: u8) -> Vec<Note> {
    match moment {
        0 => vec![
            // Relief: a breath let out, leaves settling.
            Note::new(0.0, 0.34, 69.0, Waveform::Sine)
                .gliding_to(57.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.3),
            Note::new(0.05, 0.22, 76.0, Waveform::Noise)
                .gliding_to(64.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(if detail > 0 { 0.16 } else { 0.07 }),
            Note::new(0.2, 0.3, 64.0, Waveform::Triangle)
                .with_envelope(Envelope::PLUCK)
                .with_gain(0.22),
        ],
        1 => {
            // Found: a rising minor sting, sharper each time
            // you have shaken it before.
            let root = f32::from(detail.min(4)).mul_add(2.0, 57.0);
            vec![
                Note::new(0.0, 0.16, root, Waveform::Sawtooth)
                    .gliding_to(root + 3.0)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.34),
                Note::new(0.09, 0.22, root + 12.0, Waveform::Sawtooth)
                    .gliding_to(root + 15.0)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.3),
                Note::new(0.09, 0.3, root - 12.0, Waveform::Sine)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.42),
            ]
        }
        2 => {
            // Searching close: lub-dub, quicker and higher as
            // the sweep closes on your cover.
            let tier = f32::from(detail.min(3));
            let gap = tier.mul_add(-0.045, 0.24);
            let root = tier.mul_add(3.0, 41.0);
            vec![
                Note::new(0.0, 0.14, root, Waveform::Sine)
                    .gliding_to(root - 5.0)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.5),
                Note::new(gap, 0.11, root + 4.0, Waveform::Sine)
                    .gliding_to(root - 2.0)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.38),
            ]
        }
        _ => {
            // Exposed while it searches: a dry tick climbing
            // with the budget you have burned.
            let root = f32::from(detail.min(3)).mul_add(4.0, 84.0);
            vec![
                Note::new(0.0, 0.06, root, Waveform::Square)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.18),
                Note::new(0.09, 0.06, root + 3.0, Waveform::Square)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.2),
            ]
        }
    }
}

fn hunt_notes(moment: u8, detail: u8) -> Vec<Note> {
    let level = f32::from(detail.min(2));
    match moment {
        0 => {
            if detail > 0 {
                vec![
                    Note::new(0.0, 0.16, 72.0, Waveform::Sine)
                        .gliding_to(84.0)
                        .with_envelope(Envelope::BLIP)
                        .with_gain(0.24),
                    Note::new(0.07, 0.14, 91.0, Waveform::Triangle)
                        .with_envelope(Envelope::PLUCK)
                        .with_gain(0.26),
                ]
            } else {
                vec![Note::new(0.0, 0.18, 84.0, Waveform::Sine)
                    .gliding_to(70.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.2)]
            }
        }
        1 => {
            let root = level.mul_add(3.0, 88.0);
            vec![
                Note::new(0.0, 0.07, root, Waveform::Triangle)
                    .gliding_to(root - 9.0)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.3),
                Note::new(0.06, 0.07, root - 4.0, Waveform::Triangle)
                    .gliding_to(root - 13.0)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.26),
                Note::new(0.12, 0.09, root - 8.0, Waveform::Triangle)
                    .gliding_to(root - 17.0)
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.22),
            ]
        }
        2 => {
            let root = level.mul_add(2.0, 64.0);
            vec![
                Note::new(0.0, 0.14, root, Waveform::Sine)
                    .gliding_to(root - 5.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.3),
                Note::new(0.16, 0.18, root - 2.0, Waveform::Sine)
                    .gliding_to(root - 8.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.26),
            ]
        }
        _ => {
            let root = level.mul_add(4.0, 65.0);
            let mut notes = vec![Note::new(0.0, 0.2, 41.0, Waveform::Sine)
                .gliding_to(34.0)
                .with_envelope(Envelope::BASS)
                .with_gain(0.44)];
            notes.extend(arpeggio(
                &[root, root + 7.0, root + 12.0, root + 16.0, root + 19.0],
                0.05,
                Waveform::Triangle,
                0.36,
            ));
            notes
        }
    }
}

/// Season moments: a front arriving is weather rolling in (a
/// low swell under a falling figure, darker with front level),
/// a season turning is a slow four-note year chime, attuning is
/// the sky answering in a bright arpeggio, refusal is a dull
/// thud, the forecast warning is two distant tolls, and
/// attune-ready is a soft chime that says the verb is loaded.
fn season_notes(moment: u8, detail: u8) -> Vec<Note> {
    let level = f32::from(detail.min(3));
    match moment {
        0 => {
            let root = level.mul_add(-3.0, 62.0);
            vec![
                Note::new(0.0, 0.34, root - 12.0, Waveform::Sine)
                    .gliding_to(root - 17.0)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.34),
                Note::new(0.05, 0.22, root + 12.0, Waveform::Triangle)
                    .gliding_to(root + 5.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.28),
                Note::new(0.16, 0.26, root + 7.0, Waveform::Triangle)
                    .gliding_to(root)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.24),
            ]
        }
        1 => arpeggio(
            &[57.0 + level * 2.0, 64.0 + level * 2.0, 69.0 + level * 2.0, 76.0 + level * 2.0],
            0.11,
            Waveform::Sine,
            0.34,
        ),
        2 => {
            let root = level.mul_add(3.0, 66.0);
            let mut notes = vec![Note::new(0.0, 0.2, root - 24.0, Waveform::Sine)
                .gliding_to(root - 12.0)
                .with_envelope(Envelope::BASS)
                .with_gain(0.4)];
            notes.extend(arpeggio(
                &[root, root + 7.0, root + 12.0, root + 19.0],
                0.05,
                Waveform::Triangle,
                0.36,
            ));
            notes
        }
        3 => vec![Note::new(0.0, 0.16, 45.0, Waveform::Sine)
            .gliding_to(38.0)
            .with_envelope(Envelope::BASS)
            .with_gain(0.36)],
        4 => vec![
            Note::new(0.0, 0.24, 52.0 + level * 2.0, Waveform::Sine)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.3),
            Note::new(0.22, 0.3, 52.0 + level * 2.0, Waveform::Sine)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.26),
        ],
        _ => vec![
            Note::new(0.0, 0.16, 84.0, Waveform::Sine)
                .gliding_to(91.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.26),
            Note::new(0.09, 0.18, 96.0, Waveform::Triangle)
                .with_envelope(Envelope::PLUCK)
                .with_gain(0.28),
        ],
    }
}

/// Digestion moments: a gulp is a soft downward swallow (deeper
/// for richer meals), a digestion is a warm chime that climbs
/// with the chain, stuffed is a low groan, gut view is a soft
/// two-note toggle, and a death spill is a falling scatter.
/// Calm dial confirmation: Full opens bright and wide, each
/// quieter step settles lower and softer — the sound of the
/// room exhaling.
fn calm_notes(mode: u8) -> Vec<Note> {
    let step = f32::from(mode.min(3));
    let root = step.mul_add(-6.0, 84.0);
    let gain = step.mul_add(-0.07, 0.42);
    arpeggio(
        &[root, root - 5.0, root - 12.0],
        0.09,
        Waveform::Sine,
        gain,
    )
}

fn digestion_notes(moment: u8, detail: u8) -> Vec<Note> {
    let level = f32::from(detail.min(9));
    match moment {
        0 => vec![
            Note::new(0.0, 0.14, 62.0 + level * 3.0, Waveform::Sine)
                .gliding_to(50.0 + level * 3.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.3),
            Note::new(0.05, 0.12, 45.0 + level * 2.0, Waveform::Sine)
                .gliding_to(38.0 + level * 2.0)
                .with_envelope(Envelope::BASS)
                .with_gain(0.32),
        ],
        1 => {
            let root = level.mul_add(2.0, 72.0);
            arpeggio(
                &[root, root + 7.0, root + 12.0],
                0.05,
                Waveform::Triangle,
                0.32,
            )
        }
        2 => vec![
            Note::new(0.0, 0.3, 48.0, Waveform::Sine)
                .gliding_to(41.0)
                .with_envelope(Envelope::BASS)
                .with_gain(0.42),
            Note::new(0.1, 0.24, 55.0, Waveform::Triangle)
                .gliding_to(50.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.24),
        ],
        3 => {
            if detail > 0 {
                arpeggio(&[76.0, 83.0], 0.06, Waveform::Sine, 0.26)
            } else {
                arpeggio(&[83.0, 76.0], 0.06, Waveform::Sine, 0.26)
            }
        }
        _ => vec![
            Note::new(0.0, 0.26, 70.0, Waveform::Triangle)
                .gliding_to(52.0)
                .with_envelope(Envelope::PLUCK)
                .with_gain(0.3),
            Note::new(0.08, 0.3, 45.0, Waveform::Sine)
                .gliding_to(36.0)
                .with_envelope(Envelope::BASS)
                .with_gain(0.38),
        ],
    }
}

/// Shadow phrases: low, dark, and slow — the sun changing phase is
/// a soft bell, a feast is a muffled pluck that climbs with size,
/// Umbral is a descending violet arpeggio.
fn shadow_notes(moment: u8, detail: u8) -> Vec<Note> {
    let level = f32::from(detail.min(9));
    match moment {
        0 => vec![
            Note::new(0.0, 0.4, level.mul_add(4.0, 57.0), Waveform::Sine)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.24),
            Note::new(0.12, 0.4, level.mul_add(4.0, 64.0), Waveform::Sine)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.18),
        ],
        1 => {
            let root = level.mul_add(2.0, 55.0);
            arpeggio(
                &[root, root + 3.0, root + 10.0],
                0.055,
                Waveform::Triangle,
                0.34,
            )
        }
        2 => {
            if detail > 0 {
                arpeggio(&[74.0, 69.0, 62.0, 50.0], 0.08, Waveform::Sine, 0.36)
            } else {
                arpeggio(&[50.0, 62.0], 0.09, Waveform::Sine, 0.26)
            }
        }
        _ => {
            if detail > 0 {
                arpeggio(&[62.0, 69.0], 0.06, Waveform::Sine, 0.24)
            } else {
                arpeggio(&[69.0, 62.0], 0.06, Waveform::Sine, 0.24)
            }
        }
    }
}

/// Conductor baton cues: one gesture per section. Drift settles,
/// Groove ticks the pulse in, Build climbs, Climax lands the
/// downbeat, Dread tightens around a tritone, Release exhales,
/// Nocturne is a single low bell. The cause code nudges the root
/// so a danger-driven change literally sounds higher-strung.
fn conductor_notes(moment: u8, detail: u8) -> Vec<Note> {
    let lift = f32::from(detail.min(9)) * 0.5;
    match moment {
        1 => vec![
            Note::new(0.0, 0.12, 72.0 + lift, Waveform::Triangle)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.26),
            Note::new(0.12, 0.12, 72.0 + lift, Waveform::Triangle)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.2),
        ],
        2 => arpeggio(
            &[64.0 + lift, 69.0 + lift, 76.0 + lift],
            0.07,
            Waveform::Triangle,
            0.34,
        ),
        3 => vec![
            Note::new(0.0, 0.4, 84.0, Waveform::Sine)
                .gliding_to(42.0)
                .with_envelope(Envelope::BASS)
                .with_gain(0.55),
            Note::new(0.0, 0.5, 76.0 + lift, Waveform::Triangle)
                .with_envelope(Envelope::PLUCK)
                .with_gain(0.4),
            Note::new(0.09, 0.5, 83.0 + lift, Waveform::Triangle)
                .with_envelope(Envelope::PLUCK)
                .with_gain(0.36),
        ],
        4 => vec![
            Note::new(0.0, 0.55, 57.0 + lift, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.34),
            Note::new(0.0, 0.55, 63.0 + lift, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.3)
                .with_pan(0.25),
        ],
        5 => arpeggio(&[76.0, 69.0, 64.0], 0.11, Waveform::Sine, 0.3),
        6 => vec![
            Note::new(0.0, 0.8, 52.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.3),
            Note::new(0.18, 0.8, 59.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.2),
        ],
        _ => arpeggio(&[69.0, 64.0], 0.1, Waveform::Sine, 0.26),
    }
}

/// Serpent body-language phrases: Alert is a hiss (filtered
/// noise swelling), Exhausted a long exhale, Feeding a soft
/// gulp-click, Basking/Umbral barely-there scale shimmer,
/// Sprint a breath drawn in. The rattle (moment 7) is a burst
/// of dry noise ticks that speeds and sharpens with severity.
fn serpent_notes(moment: u8, detail: u8) -> Vec<Note> {
    match moment {
        7 => {
            let ticks = 5 + u32::from(detail.min(4));
            let gap = f32::from(detail.min(4)).mul_add(-0.006, 0.045);
            (0..ticks)
                .map(|i| {
                    #[expect(
                        clippy::cast_precision_loss,
                        reason = "rattle tick index is tiny"
                    )]
                    let at = i as f32 * gap;
                    Note::new(at, 0.03, f32::from(detail.min(4)).mul_add(3.0, 96.0), Waveform::Noise)
                        .with_envelope(Envelope::BLIP)
                        .with_gain(0.32)
                })
                .collect()
        },
        4 => vec![
            Note::new(0.0, 0.34, 88.0, Waveform::Noise)
                .gliding_to(76.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.3),
            Note::new(0.05, 0.2, 64.0, Waveform::Triangle)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.16),
        ],
        6 => vec![Note::new(0.0, 0.5, 62.0, Waveform::Noise)
            .gliding_to(50.0)
            .with_envelope(Envelope::PAD)
            .with_gain(0.2)],
        2 => arpeggio(&[58.0, 52.0], 0.09, Waveform::Sine, 0.22),
        3 => vec![Note::new(0.0, 0.22, 70.0, Waveform::Noise)
            .gliding_to(82.0)
            .with_envelope(Envelope::BLIP)
            .with_gain(0.18)],
        5 => arpeggio(&[76.0, 83.0], 0.12, Waveform::Sine, 0.18),
        1 => arpeggio(&[72.0, 79.0], 0.14, Waveform::Sine, 0.14),
        _ => vec![Note::new(0.0, 0.16, 66.0, Waveform::Noise)
            .with_envelope(Envelope::BLIP)
            .with_gain(0.1)],
    }
}

/// Chronicle phrases: a pencil scratch for a major beat, a page
/// swish for turning the debrief, a rising assignment stamp when
/// an objective starts, a small press-bell arpeggio when it
/// completes, and a low front-page thump at the finale.
fn chronicle_notes(moment: u8, detail: u8) -> Vec<Note> {
    match moment {
        0 => arpeggio(&[64.0, 71.0, 76.0], 0.09, Waveform::Triangle, 0.24),
        1 => arpeggio(&[72.0, 76.0, 79.0, 84.0], 0.08, Waveform::Sine, 0.3),
        3 => vec![
            Note::new(0.0, 0.5, 48.0, Waveform::Triangle)
                .gliding_to(43.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.34),
            Note::new(0.04, 0.24, 84.0, Waveform::Noise)
                .gliding_to(72.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.12),
        ],
        4 => vec![
            Note::new(0.0, 0.16, 78.0 + f32::from(detail.min(8)), Waveform::Noise)
                .gliding_to(66.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.14),
        ],
        _ => {
            let lift = f32::from(detail.saturating_sub(70).min(30)) * 0.2;
            vec![
                Note::new(0.0, 0.1, 82.0 + lift, Waveform::Noise)
                    .gliding_to(74.0 + lift)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.12),
                Note::new(0.07, 0.14, 69.0 + lift, Waveform::Triangle)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.16),
            ]
        },
    }
}

/// Scent phrases: a sniff is two short breaths of filtered noise,
/// pitched by what was smelled and how strongly; danger scent is
/// a low warning growl under the breath; a tracked arrival pays
/// with a warm rising arpeggio; the overlay toggle breathes in
/// or out.
fn scent_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Sniffed food / prey / rival: breath pitch climbs with
        // strength, prey brightest, rival darkest.
        0..=2 => {
            let base = tier.mul_add(
                0.7,
                match moment {
                    1 => 84.0,
                    2 => 66.0,
                    _ => 74.0,
                },
            );
            vec![
                Note::new(0.0, 0.09, base, Waveform::Noise)
                    .gliding_to(base + 10.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.16),
                Note::new(0.11, 0.07, base + 6.0, Waveform::Noise)
                    .gliding_to(base + 14.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.12),
            ]
        },
        // Overlay toggled: inhale up, exhale down.
        3 => {
            if detail > 0 {
                vec![Note::new(0.0, 0.22, 62.0, Waveform::Noise)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.18)]
            } else {
                vec![Note::new(0.0, 0.22, 84.0, Waveform::Noise)
                    .gliding_to(60.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.16)]
            }
        },
        // Danger scent: breath over a low growl.
        4 => vec![
            Note::new(0.0, 0.1, 92.0, Waveform::Noise)
                .gliding_to(80.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.2),
            Note::new(0.04, 0.36, 49.0, Waveform::Sawtooth)
                .gliding_to(43.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.26),
        ],
        // Tracked arrival: the nose was right.
        _ => arpeggio(&[69.0, 76.0, 81.0, 88.0], 0.07, Waveform::Sine, 0.28),
    }
}

/// Terrain phrases: a summit is a bright bell over wind, a
/// gravity bonus is the long slide down, a valley rest is a low
/// warm settle, the toggle rises or falls, and a steep climb
/// strains upward and does not arrive.
fn terrain_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Summit: bell pitch climbs with the level claimed.
        0 => vec![
            Note::new(0.0, 0.5, 76.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.3),
            Note::new(0.08, 0.4, 88.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.2),
            Note::new(0.0, 0.35, 58.0, Waveform::Noise)
                .gliding_to(70.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.1),
        ],
        // Gravity bonus: the slide, longer for a bigger drop.
        1 => vec![
            Note::new(0.0, 0.12 + tier * 0.02, 84.0, Waveform::Sine)
                .gliding_to(60.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.26),
            Note::new(0.16 + tier * 0.02, 0.18, 72.0, Waveform::Sine)
                .gliding_to(84.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.22),
        ],
        // Valley rest: settle low and warm.
        2 => vec![
            Note::new(0.0, 0.4, 55.0, Waveform::Triangle)
                .gliding_to(50.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.24),
            Note::new(0.1, 0.35, 62.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.16),
        ],
        // Heightmap toggled: rise to show, fall to hide.
        3 => {
            if detail > 0 {
                vec![Note::new(0.0, 0.25, 57.0, Waveform::Triangle)
                    .gliding_to(76.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.18)]
            } else {
                vec![Note::new(0.0, 0.25, 76.0, Waveform::Triangle)
                    .gliding_to(57.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.16)]
            }
        },
        // Steep climb: strain up, slip back.
        _ => vec![
            Note::new(0.0, 0.16, 50.0 + tier, Waveform::Sawtooth)
                .gliding_to(58.0 + tier)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.18),
            Note::new(0.17, 0.14, 56.0 + tier, Waveform::Sawtooth)
                .gliding_to(48.0 + tier)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.14),
        ],
    }
}

/// Water phrases: a spring is bright droplets over a low
/// pool, a surge is the current carrying you up and over, a
/// splash is noise breaking, the toggle rises or falls like a
/// waterline, a strong current strains against the flow, a
/// flood swells, and ice is a thin high crack over stillness.
fn water_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Spring: droplet arpeggio, higher for higher springs.
        0 => vec![
            Note::new(0.0, 0.3, 79.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.26),
            Note::new(0.07, 0.3, 86.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.22),
            Note::new(0.14, 0.45, 91.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.2),
            Note::new(0.0, 0.5, 52.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.14),
        ],
        // Surge: carried downstream, longer for a longer ride.
        1 => vec![
            Note::new(0.0, 0.14 + tier * 0.02, 64.0, Waveform::Sine)
                .gliding_to(84.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.26),
            Note::new(0.1 + tier * 0.02, 0.3, 76.0, Waveform::Noise)
                .gliding_to(88.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.12),
        ],
        // Splash: a burst of water noise, deeper is lower.
        2 => vec![
            Note::new(0.0, 0.22, 72.0 - tier * 4.0, Waveform::Noise)
                .gliding_to(48.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.24),
            Note::new(0.05, 0.18, 84.0, Waveform::Sine)
                .gliding_to(69.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.16),
        ],
        // Overlay toggled: waterline rises to show, falls to hide.
        3 => {
            if detail > 0 {
                vec![Note::new(0.0, 0.25, 60.0, Waveform::Sine)
                    .gliding_to(79.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.18)]
            } else {
                vec![Note::new(0.0, 0.25, 79.0, Waveform::Sine)
                    .gliding_to(60.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.16)]
            }
        },
        // Strong current: strain against the flow, slip back.
        4 => vec![
            Note::new(0.0, 0.2, 46.0 + tier, Waveform::Sawtooth)
                .gliding_to(54.0 + tier)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.16),
            Note::new(0.0, 0.3, 58.0, Waveform::Noise)
                .gliding_to(70.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.12),
        ],
        // Flood level changed: a slow swell, pitch by level.
        5 => vec![
            Note::new(0.0, 0.6, 43.0 + tier * 5.0, Waveform::Triangle)
                .gliding_to(50.0 + tier * 5.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.24),
            Note::new(0.0, 0.6, 64.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.1),
        ],
        // Freeze cracks high and thin; thaw drips back down.
        _ => {
            if detail > 0 {
                vec![
                    Note::new(0.0, 0.12, 96.0, Waveform::Sine)
                        .gliding_to(88.0)
                        .with_envelope(Envelope::BLIP)
                        .with_gain(0.18),
                    Note::new(0.09, 0.3, 84.0, Waveform::Sine)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.14),
                ]
            } else {
                vec![Note::new(0.0, 0.35, 84.0, Waveform::Sine)
                    .gliding_to(67.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.18)]
            }
        },
    }
}

/// Flora phrases: an ambush is leaves parting on a soft
/// strike, a rustle is dry brush noise, hiding settles low,
/// the toggle grows up or folds down, planting is a small
/// seed-drop plink, and bloom/wilt swell or sag.
fn flora_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Ambush: brush burst, then the strike lands.
        0 => vec![
            Note::new(0.0, 0.16, 76.0, Waveform::Noise)
                .gliding_to(58.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.2),
            Note::new(0.06, 0.3, 69.0 + tier, Waveform::Triangle)
                .gliding_to(81.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.24),
            Note::new(0.14, 0.4, 88.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.18),
        ],
        // Rustle: dry leaves, denser is louder and lower.
        1 => vec![
            Note::new(0.0, 0.28, 82.0 - tier * 2.0, Waveform::Noise)
                .gliding_to(64.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.22),
            Note::new(0.08, 0.2, 90.0, Waveform::Noise)
                .gliding_to(72.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.12),
        ],
        // Hidden: everything settles into the grass.
        2 => vec![
            Note::new(0.0, 0.4, 64.0, Waveform::Sine)
                .gliding_to(57.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.16),
            Note::new(0.12, 0.35, 76.0, Waveform::Noise)
                .gliding_to(69.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.07),
        ],
        // Overlay toggled: growth rises to show, folds to hide.
        3 => {
            if detail > 0 {
                vec![Note::new(0.0, 0.25, 57.0, Waveform::Triangle)
                    .gliding_to(74.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.18)]
            } else {
                vec![Note::new(0.0, 0.25, 74.0, Waveform::Triangle)
                    .gliding_to(57.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.16)]
            }
        },
        // Seeds planted: a small plink, higher as they add up.
        4 => vec![
            Note::new(0.0, 0.18, 79.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.18),
            Note::new(0.05, 0.22, 86.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.13),
        ],
        // Bloom swells up; wilt sags down.
        _ => {
            if detail > 0 {
                vec![
                    Note::new(0.0, 0.6, 52.0, Waveform::Triangle)
                        .gliding_to(64.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.22),
                    Note::new(0.1, 0.5, 71.0, Waveform::Sine)
                        .gliding_to(79.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.16),
                ]
            } else {
                vec![
                    Note::new(0.0, 0.6, 64.0, Waveform::Triangle)
                        .gliding_to(50.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.2),
                    Note::new(0.1, 0.5, 57.0, Waveform::Noise)
                        .gliding_to(45.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.08),
                ]
            }
        },
    }
}

/// Wind phrases: a downwind strike is air parting on a soft
/// hit, a tailwind run rises, a gust is broadband whoosh, the
/// toggle breathes in or out, a veer turns a fifth, seeds
/// plink away downwind, and prey winding you is a startle.
fn wind_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Downwind bonus: whoosh in, strike lands.
        0 => vec![
            Note::new(0.0, 0.22, 88.0, Waveform::Noise)
                .gliding_to(64.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.18),
            Note::new(0.08, 0.32, 72.0 + tier, Waveform::Triangle)
                .gliding_to(84.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.22),
        ],
        // Tailwind run: rising air, longer with the streak.
        1 => vec![
            Note::new(0.0, 0.4, 60.0 + tier, Waveform::Noise)
                .gliding_to(84.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.16),
            Note::new(0.1, 0.35, 79.0, Waveform::Sine)
                .gliding_to(91.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.14),
        ],
        // Gust: broadband surge, faster is louder/higher.
        2 => vec![
            Note::new(0.0, 0.45, tier.mul_add(2.0, 70.0), Waveform::Noise)
                .gliding_to(tier.mul_add(2.0, 96.0))
                .with_envelope(Envelope::PAD)
                .with_gain(0.24),
            Note::new(0.18, 0.35, 96.0, Waveform::Noise)
                .gliding_to(72.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.14),
        ],
        // Overlay toggled: breath in to show, out to hide.
        3 => {
            if detail > 0 {
                vec![Note::new(0.0, 0.3, 65.0, Waveform::Noise)
                    .gliding_to(89.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.15)]
            } else {
                vec![Note::new(0.0, 0.3, 89.0, Waveform::Noise)
                    .gliding_to(65.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.13)]
            }
        },
        // Veer: the air turns a fifth, direction by compass.
        4 => vec![
            Note::new(0.0, 0.35, 67.0 + tier, Waveform::Triangle)
                .gliding_to(74.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.16),
        ],
        // Seeds blown: small plinks scattering downwind.
        5 => vec![
            Note::new(0.0, 0.16, 84.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.14),
            Note::new(0.07, 0.2, 91.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.1),
        ],
        // Prey winded you: a startled double-blip.
        _ => vec![
            Note::new(0.0, 0.14, 93.0, Waveform::Triangle)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.2),
            Note::new(0.12, 0.2, 98.0, Waveform::Triangle)
                .gliding_to(86.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.18),
        ],
    }
}

/// Thermal phrases: a sweet bonus is a warm major pad, warming
/// up rises, cooling off falls like water, the toggle breathes,
/// torpid shivers on a tremolo pair, overheating sizzles, and a
/// basking run glows.
fn thermal_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Sweet bonus: sun-warmed strike.
        0 => vec![
            Note::new(0.0, 0.4, 72.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.22),
            Note::new(0.08, 0.4, 79.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.18),
            Note::new(0.16, 0.45, 84.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.16),
        ],
        // Warmed up: rising fifth into the sun.
        1 => vec![
            Note::new(0.0, 0.3, 64.0 + tier, Waveform::Triangle)
                .gliding_to(76.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.18),
        ],
        // Cooled off: falling plink, river relief.
        2 => vec![
            Note::new(0.0, 0.3, 84.0, Waveform::Sine)
                .gliding_to(69.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.18),
            Note::new(0.12, 0.25, 76.0, Waveform::Sine)
                .gliding_to(64.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.12),
        ],
        // Overlay toggled: warm in, cool out.
        3 => {
            if detail > 0 {
                vec![Note::new(0.0, 0.3, 69.0, Waveform::Triangle)
                    .gliding_to(81.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.15)]
            } else {
                vec![Note::new(0.0, 0.3, 81.0, Waveform::Triangle)
                    .gliding_to(69.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.13)]
            }
        },
        // Torpid: shivering tremolo pair.
        4 => vec![
            Note::new(0.0, 0.14, 88.0, Waveform::Sine)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.16),
            Note::new(0.1, 0.14, 86.0, Waveform::Sine)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.16),
            Note::new(0.2, 0.2, 84.0, Waveform::Sine)
                .gliding_to(79.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.14),
        ],
        // Overheating: sizzling noise over a warning tone.
        5 => vec![
            Note::new(0.0, 0.4, 96.0, Waveform::Noise)
                .gliding_to(84.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.16),
            Note::new(0.05, 0.3, 91.0, Waveform::Triangle)
                .gliding_to(86.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.18),
        ],
        // Basking run: slow glow.
        _ => vec![
            Note::new(0.0, 0.5, 67.0 + tier, Waveform::Sine)
                .gliding_to(74.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.16),
        ],
    }
}

fn echo_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Silent catch: one soft strike, then nothing. The
        // hush is the point.
        0 => vec![
            Note::new(0.0, 0.35, 76.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.16),
            Note::new(0.18, 0.4, 88.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.08),
        ],
        // Quiet run: barely-there rising breath.
        1 => vec![Note::new(0.0, 0.5, 64.0 + tier, Waveform::Sine)
            .gliding_to(71.0 + tier)
            .with_envelope(Envelope::PAD)
            .with_gain(0.08)],
        // Loud warning: brush crash over a low alarm.
        2 => vec![
            Note::new(0.0, 0.35, 72.0, Waveform::Noise)
                .gliding_to(58.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.20),
            Note::new(0.02, 0.3, 52.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.18),
        ],
        // Overlay toggled: ring out, ring in.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.3, 81.0, Waveform::Sine)
                    .gliding_to(69.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.12)]
            } else {
                vec![Note::new(0.0, 0.3, 69.0, Waveform::Sine)
                    .gliding_to(81.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.10)]
            }
        },
    }
}

fn decay_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Harvest: earthy pluck ladder, richer soil higher.
        0 => vec![
            Note::new(0.0, 0.3, 57.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.18),
            Note::new(0.09, 0.35, 64.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.15),
            Note::new(0.18, 0.45, 69.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.14),
        ],
        // Rich ground: a slow bloom chord from the soil.
        1 => vec![
            Note::new(0.0, 0.7, 53.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.14),
            Note::new(0.12, 0.7, 60.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.12),
            Note::new(0.24, 0.8, 67.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.10),
        ],
        // Stench warning: one sour buzz, unmistakable.
        2 => vec![
            Note::new(0.0, 0.4, 46.0 + tier, Waveform::Sawtooth)
                .gliding_to(43.0 + tier)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.14),
            Note::new(0.02, 0.35, 47.0 + tier, Waveform::Sawtooth)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.10),
        ],
        // Overlay toggled: dig down, cover up.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.3, 62.0, Waveform::Triangle)
                    .gliding_to(50.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.12)]
            } else {
                vec![Note::new(0.0, 0.3, 50.0, Waveform::Triangle)
                    .gliding_to(62.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.10)]
            }
        },
    }
}

fn fire_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Ember eat: a warm pluck through smoke, thicker
        // screen higher.
        0 => vec![
            Note::new(0.0, 0.3, 62.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.16),
            Note::new(0.09, 0.4, 69.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.14),
        ],
        // Ignition / wildfire: crackle rising into flare,
        // more cells aflame, higher and louder.
        1 => vec![
            Note::new(0.0, 0.25, 50.0 + tier, Waveform::Noise)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.10),
            Note::new(0.06, 0.5, 57.0 + tier, Waveform::Sawtooth)
                .gliding_to(69.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.13),
            Note::new(0.16, 0.6, 64.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.11),
        ],
        // Burn warning: one searing buzz, unmistakable.
        2 => vec![
            Note::new(0.0, 0.4, 71.0 + tier, Waveform::Sawtooth)
                .gliding_to(66.0 + tier)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.15),
            Note::new(0.02, 0.35, 72.0 + tier, Waveform::Sawtooth)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.10),
        ],
        // Overlay toggled: strike, or bank the coals.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.3, 55.0, Waveform::Triangle)
                    .gliding_to(67.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.12)]
            } else {
                vec![Note::new(0.0, 0.3, 67.0, Waveform::Triangle)
                    .gliding_to(55.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.10)]
            }
        },
    }
}

fn mycelium_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Harvest / tremor eat: a soft pluck through
        // the threads, riper cap higher.
        0 => vec![
            Note::new(0.0, 0.3, 57.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.15),
            Note::new(0.08, 0.45, 64.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.13),
        ],
        // Flush: a damp bloom chord, more caps wider.
        1 => vec![
            Note::new(0.0, 0.5, 52.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.13),
            Note::new(0.07, 0.5, 59.0 + tier / 2.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.12),
            Note::new(0.14, 0.6, 66.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.11),
        ],
        // Planted: one low thump into damp ground.
        2 => vec![
            Note::new(0.0, 0.35, 45.0 + tier, Waveform::Sine)
                .gliding_to(52.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.14),
        ],
        // Overlay toggled: threads up, or back underground.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.3, 53.0, Waveform::Triangle)
                    .gliding_to(65.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.11)]
            } else {
                vec![Note::new(0.0, 0.3, 65.0, Waveform::Triangle)
                    .gliding_to(53.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.09)]
            }
        },
    }
}

fn pollinator_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Harvest: a bright pluck, riper or richer higher.
        0 => vec![
            Note::new(0.0, 0.25, 69.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.16),
            Note::new(0.07, 0.4, 76.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.13),
        ],
        // Sting / angry colony / hive burned: one honest
        // buzz, falling.
        1 => vec![
            Note::new(0.0, 0.35, 88.0, Waveform::Square)
                .gliding_to(74.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.1),
            Note::new(0.05, 0.3, 91.0, Waveform::Square)
                .gliding_to(77.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.07),
        ],
        // Pollination / superbloom / honey ready: a
        // sunny arpeggio over the flowers.
        2 => vec![
            Note::new(0.0, 0.4, 64.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.12),
            Note::new(0.07, 0.4, 71.0 + tier / 2.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.12),
            Note::new(0.14, 0.5, 78.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.11),
        ],
        // Overlay toggled: wings up, or back to the hive.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.3, 67.0, Waveform::Triangle)
                    .gliding_to(79.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.11)]
            } else {
                vec![Note::new(0.0, 0.3, 79.0, Waveform::Triangle)
                    .gliding_to(67.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.09)]
            }
        },
    }
}

fn aviary_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Dawn chorus / murmuration: layered chirps
        // climbing over each other, more singers
        // higher and denser.
        0 => {
            let mut notes = Vec::new();
            let voices = 3 + detail.min(9) / 3;
            for voice in 0..voices {
                let base = 84.0 + f32::from(voice) * 3.0;
                let start = f32::from(voice) * 0.09;
                notes.push(
                    Note::new(start, 0.12, base, Waveform::Sine)
                        .gliding_to(base + 7.0)
                        .with_envelope(Envelope::BLIP)
                        .with_gain(0.1),
                );
                notes.push(
                    Note::new(
                        start + 0.13,
                        0.1,
                        base + 9.0,
                        Waveform::Sine,
                    )
                    .gliding_to(base + 4.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.08),
                );
            }
            notes
        },
        // Alarm: short harsh repeated chips; the owl
        // (detail 15) gets two low hoots instead.
        1 => {
            if detail >= 15 {
                vec![
                    Note::new(0.0, 0.28, 57.0, Waveform::Sine)
                        .gliding_to(54.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.16),
                    Note::new(0.34, 0.4, 55.0, Waveform::Sine)
                        .gliding_to(52.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.15),
                ]
            } else {
                (0..3u8)
                    .map(|chip| {
                        Note::new(
                            f32::from(chip) * 0.09,
                            0.07,
                            92.0 + tier / 2.0,
                            Waveform::Square,
                        )
                        .gliding_to(84.0)
                        .with_envelope(Envelope::BLIP)
                        .with_gain(0.09)
                    })
                    .collect()
            }
        },
        // Roost return / seed drop / fledging: one
        // soft descending settle.
        2 => vec![
            Note::new(0.0, 0.2, 79.0 + tier / 3.0, Waveform::Sine)
                .gliding_to(72.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.1),
            Note::new(0.12, 0.3, 72.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.08),
        ],
        // Overlay toggled: wings up, or back to roost.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.25, 76.0, Waveform::Sine)
                    .gliding_to(88.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.1)]
            } else {
                vec![Note::new(0.0, 0.25, 88.0, Waveform::Sine)
                    .gliding_to(76.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.1)]
            }
        },
    }
}

fn burrow_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Worm feast / eaten / mole caught: wet pops
        // climbing; the mole (detail 15) gets a fat
        // low thud under them.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.09, 66.0 + tier, Waveform::Sine)
                    .gliding_to(78.0 + tier)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.1),
                Note::new(0.08, 0.09, 74.0 + tier, Waveform::Sine)
                    .gliding_to(86.0 + tier)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.09),
            ];
            if detail >= 15 {
                notes.push(
                    Note::new(0.0, 0.35, 45.0, Waveform::Triangle)
                        .gliding_to(38.0)
                        .with_envelope(Envelope::BASS)
                        .with_gain(0.18),
                );
            }
            notes
        },
        // Fled / dove / flood: a quick scrabble away
        // and down.
        1 => (0..4u8)
            .map(|chip| {
                Note::new(
                    f32::from(chip) * 0.06,
                    0.06,
                    88.0 - f32::from(chip) * 6.0,
                    Waveform::Noise,
                )
                .with_envelope(Envelope::BLIP)
                .with_gain(0.07)
            })
            .collect(),
        // Molehill / shelter / relocation: one soft
        // earth thud settling.
        2 => vec![
            Note::new(0.0, 0.22, 52.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(44.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.12),
            Note::new(0.1, 0.18, 64.0, Waveform::Sine)
                .gliding_to(58.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.07),
        ],
        // Overlay toggled: down the hole, or back up.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.25, 72.0, Waveform::Sine)
                    .gliding_to(52.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.1)]
            } else {
                vec![Note::new(0.0, 0.25, 52.0, Waveform::Sine)
                    .gliding_to(72.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.1)]
            }
        },
    }
}

fn dew_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Dewfall / drink / pearl: glassy droplets
        // falling upward; the pearl (detail 15) rings.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.12, 84.0 + tier, Waveform::Sine)
                    .gliding_to(96.0 + tier)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.09),
                Note::new(0.09, 0.12, 91.0 + tier, Waveform::Sine)
                    .gliding_to(103.0 + tier)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.08),
            ];
            if detail >= 15 {
                notes.push(
                    Note::new(0.18, 0.3, 108.0, Waveform::Sine)
                        .gliding_to(112.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.1),
                );
            }
            notes
        },
        // Hoarfrost / fog / frostbite: a cold crackle
        // settling, lower as it thickens.
        1 => (0..4u8)
            .map(|chip| {
                Note::new(
                    f32::from(chip) * 0.07,
                    0.07,
                    96.0 - f32::from(chip) * 5.0 - tier / 2.0,
                    Waveform::Triangle,
                )
                .with_envelope(Envelope::BLIP)
                .with_gain(0.06)
            })
            .collect(),
        // Burn-off / melt: one warm sigh upward.
        2 => vec![
            Note::new(0.0, 0.28, 62.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(79.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.09),
            Note::new(0.12, 0.2, 74.0, Waveform::Sine)
                .gliding_to(86.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
        ],
        // Overlay toggled: bead, or dry.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.22, 88.0, Waveform::Sine)
                    .gliding_to(100.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.08)]
            } else {
                vec![Note::new(0.0, 0.22, 100.0, Waveform::Sine)
                    .gliding_to(88.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.08)]
            }
        },
    }
}

fn firefly_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Emergence / synchrony: soft chimes rising
        // together; the wave (detail 15) rings in
        // unison.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.16, 88.0 + tier / 2.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.07),
                Note::new(0.1, 0.16, 95.0 + tier / 2.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.06),
            ];
            if detail >= 15 {
                notes.push(
                    Note::new(0.2, 0.34, 100.0, Waveform::Sine)
                        .gliding_to(105.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.09),
                );
                notes.push(
                    Note::new(0.2, 0.34, 107.0, Waveform::Sine)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.07),
                );
            }
            notes
        },
        // Caught / lantern lit: one warm blink of
        // sound, held.
        1 => vec![
            Note::new(0.0, 0.12, 93.0 + tier, Waveform::Sine)
                .gliding_to(100.0 + tier)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.09),
            Note::new(0.12, 0.3, 100.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.07),
        ],
        // Scatter / lights out: the chimes fall away.
        2 => vec![
            Note::new(0.0, 0.2, 96.0 - tier / 2.0, Waveform::Sine)
                .gliding_to(84.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.14, 0.24, 88.0, Waveform::Sine)
                .gliding_to(76.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Overlay toggled: glow, or dark.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.22, 92.0, Waveform::Sine)
                    .gliding_to(104.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.08)]
            } else {
                vec![Note::new(0.0, 0.22, 104.0, Waveform::Sine)
                    .gliding_to(92.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.08)]
            }
        },
    }
}

fn tide_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // High water / spring / surge: a low swell
        // breathing in; spring and surge (detail 15)
        // crest with a foam hiss on top.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.5, 45.0 + tier / 3.0, Waveform::Sine)
                    .gliding_to(52.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.10),
                Note::new(0.12, 0.42, 57.0, Waveform::Triangle)
                    .gliding_to(64.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.06),
            ];
            if detail >= 15 {
                notes.push(
                    Note::new(0.2, 0.3, 76.0, Waveform::Noise)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Gift collected: a shell-bright plink.
        1 => vec![
            Note::new(0.0, 0.14, 88.0 + tier, Waveform::Sine)
                .gliding_to(96.0 + tier)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.09),
            Note::new(0.1, 0.26, 101.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
        ],
        // Low water / washed away: the swell breathes
        // back out and leaves the flat quiet.
        2 => vec![
            Note::new(0.0, 0.5, 57.0, Waveform::Sine)
                .gliding_to(45.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.08),
            Note::new(0.16, 0.36, 69.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(60.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Overlay toggled: shore in, or shore out.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.3, 52.0, Waveform::Sine)
                    .gliding_to(64.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.08)]
            } else {
                vec![Note::new(0.0, 0.3, 64.0, Waveform::Sine)
                    .gliding_to(52.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.08)]
            }
        },
    }
}
fn butterfly_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Emergence / kaleidoscope: wings unfold —
        // a flutter rising, then settling open.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.16, 79.0, Waveform::Triangle)
                    .gliding_to(91.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.08),
                Note::new(0.1, 0.3, 86.0, Waveform::Sine)
                    .gliding_to(98.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.07),
            ];
            if detail >= 15 {
                notes.push(
                    Note::new(0.2, 0.34, 103.0, Waveform::Sine)
                        .gliding_to(110.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.06),
                );
            }
            notes
        },
        // Escort / nectar: a companionable two-note
        // flutter that climbs with the tally.
        1 => vec![
            Note::new(0.0, 0.12, 84.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(91.0 + tier / 2.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.08),
            Note::new(0.09, 0.2, 91.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(84.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
        ],
        // Scatter / roost: the flutter falls away
        // into the leaves.
        2 => vec![
            Note::new(0.0, 0.2, 91.0 - tier / 2.0, Waveform::Triangle)
                .gliding_to(79.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.14, 0.3, 84.0, Waveform::Sine)
                .gliding_to(72.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Overlay toggled: wings in, or wings out.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.2, 84.0, Waveform::Triangle)
                    .gliding_to(96.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.08)]
            } else {
                vec![Note::new(0.0, 0.2, 96.0, Waveform::Triangle)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.08)]
            }
        },
    }
}

fn frog_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Full chorus: croaks answering across the
        // pond, low to high, more voices with detail.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.22, 43.0, Waveform::Square)
                    .gliding_to(38.0)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.09),
                Note::new(0.14, 0.22, 50.0, Waveform::Square)
                    .gliding_to(45.0)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.08),
                Note::new(0.28, 0.26, 57.0, Waveform::Triangle)
                    .gliding_to(52.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.07),
            ];
            if detail >= 6 {
                notes.push(
                    Note::new(0.42, 0.3, 64.0, Waveform::Triangle)
                        .gliding_to(59.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.06),
                );
            }
            notes
        },
        // Duet / maturation: one croak, answered a
        // third higher; climbs with the tally.
        1 => vec![
            Note::new(0.0, 0.2, 48.0 + tier / 2.0, Waveform::Square)
                .gliding_to(43.0 + tier / 2.0)
                .with_envelope(Envelope::BASS)
                .with_gain(0.09),
            Note::new(0.16, 0.24, 55.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(50.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.07),
        ],
        // Plop / silence: a splash that sinks, then
        // nothing.
        2 => vec![
            Note::new(0.0, 0.14, 62.0 - tier, Waveform::Sine)
                .gliding_to(40.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.09),
            Note::new(0.1, 0.3, 45.0, Waveform::Sine)
                .gliding_to(36.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Overlay toggled: one croak, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.2, 48.0, Waveform::Square)
                    .gliding_to(55.0)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.08)]
            } else {
                vec![Note::new(0.0, 0.2, 55.0, Waveform::Square)
                    .gliding_to(43.0)
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.08)]
            }
        },
    }
}

fn dragonfly_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Squadron: wing hums darting past, rising
        // with the number airborne.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.18, 72.0, Waveform::Triangle)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.07),
                Note::new(0.1, 0.18, 76.0, Waveform::Triangle)
                    .gliding_to(88.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.06),
                Note::new(0.2, 0.22, 79.0, Waveform::Sine)
                    .gliding_to(91.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
            ];
            if detail >= 6 {
                notes.push(
                    Note::new(0.32, 0.26, 84.0, Waveform::Sine)
                        .gliding_to(96.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.05),
                );
            }
            notes
        },
        // Draft / maturation: one hum swept past,
        // answered higher; climbs with the tally.
        1 => vec![
            Note::new(0.0, 0.16, 74.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(86.0 + tier / 2.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.07),
            Note::new(0.12, 0.2, 81.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(89.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
        ],
        // Scatter / grounding: a hum that drops away
        // to the reeds, then nothing.
        2 => vec![
            Note::new(0.0, 0.14, 84.0 - tier, Waveform::Triangle)
                .gliding_to(64.0)
                .with_envelope(Envelope::BLIP)
                .with_gain(0.07),
            Note::new(0.1, 0.28, 62.0, Waveform::Sine)
                .gliding_to(55.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Overlay toggled: one dart, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.16, 72.0, Waveform::Triangle)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.06)]
            } else {
                vec![Note::new(0.0, 0.16, 84.0, Waveform::Triangle)
                    .gliding_to(69.0)
                    .with_envelope(Envelope::BLIP)
                    .with_gain(0.06)]
            }
        },
    }
}

fn snail_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Procession: slow rasps answering each
        // other across the damp ground, more of
        // them as the parade grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.4, 55.0, Waveform::Sine)
                    .gliding_to(57.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.06),
                Note::new(0.3, 0.4, 59.0, Waveform::Sine)
                    .gliding_to(60.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.6, 0.5, 62.0, Waveform::Sine)
                    .gliding_to(64.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
            ];
            if detail >= 8 {
                notes.push(
                    Note::new(0.9, 0.5, 67.0, Waveform::Sine)
                        .gliding_to(69.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Pace / maturation: one unhurried rasp,
        // answered a little higher; climbs with
        // the tally.
        1 => vec![
            Note::new(0.0, 0.35, 57.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(60.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.35, 0.45, 64.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(67.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Retreat / sealing: a rasp that slows to
        // a stop inside the shell.
        2 => vec![
            Note::new(0.0, 0.3, 62.0 - tier, Waveform::Sine)
                .gliding_to(53.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.3, 0.5, 50.0, Waveform::Sine)
                .gliding_to(46.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Overlay toggled: one slow glide, up or
        // down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.35, 55.0, Waveform::Sine)
                    .gliding_to(62.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05)]
            } else {
                vec![Note::new(0.0, 0.35, 62.0, Waveform::Sine)
                    .gliding_to(53.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05)]
            }
        },
    }
}

fn hedgehog_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Snuffle: snuffles answering each
        // other across the leaf litter, more of
        // them as the snuffle grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.4, 69.0, Waveform::Sine)
                    .gliding_to(57.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.06),
                Note::new(0.3, 0.4, 66.0, Waveform::Sine)
                    .gliding_to(60.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.6, 0.5, 69.0, Waveform::Sine)
                    .gliding_to(64.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
            ];
            if detail >= 8 {
                notes.push(
                    Note::new(0.9, 0.5, 67.0, Waveform::Sine)
                        .gliding_to(69.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Amble / maturation: one busy snuffle,
        // answered a little higher; climbs with
        // the tally.
        1 => vec![
            Note::new(0.0, 0.35, 57.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(60.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.35, 0.45, 64.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(67.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Curl / sealing: a snuffle that stops
        // as the ball curls shut.
        2 => vec![
            Note::new(0.0, 0.3, 62.0 - tier, Waveform::Sine)
                .gliding_to(53.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.3, 0.5, 50.0, Waveform::Sine)
                .gliding_to(46.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Anointing / courtship / wake: a frothy
        // rising snuffle, tongue working.
        4 => vec![
            Note::new(0.0, 0.3, 60.0 + tier / 3.0, Waveform::Sine)
                .gliding_to(66.0 + tier / 3.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.25, 0.3, 66.0 + tier / 3.0, Waveform::Sine)
                .gliding_to(72.0 + tier / 3.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.5, 0.45, 72.0 + tier / 3.0, Waveform::Sine)
                .gliding_to(69.0 + tier / 3.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Witness / verb paid: a pleased two-note
        // snuffle, climbing with the tally.
        5 => vec![
            Note::new(0.0, 0.35, 62.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(67.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.35, 0.5, 69.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(74.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Founding / mate / train / emergence: the
        // hedgerow claimed, a low warm figure.
        6 => vec![
            Note::new(0.0, 0.45, 53.0, Waveform::Sine)
                .gliding_to(57.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.4, 0.45, 60.0, Waveform::Sine)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.8, 0.6, 67.0, Waveform::Sine)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Overlay toggled: one short snuffle, up or
        // down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.35, 69.0, Waveform::Sine)
                    .gliding_to(62.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05)]
            } else {
                vec![Note::new(0.0, 0.35, 69.0, Waveform::Sine)
                    .gliding_to(53.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05)]
            }
        },
    }
}

fn raccoon_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Gaze: churrs answering each other along
        // the shore, more as the gaze grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.35, 64.0, Waveform::Sine)
                    .gliding_to(60.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.06),
                Note::new(0.25, 0.35, 67.0, Waveform::Sine)
                    .gliding_to(63.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.5, 0.45, 64.0, Waveform::Sine)
                    .gliding_to(69.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
            ];
            if detail >= 8 {
                notes.push(
                    Note::new(0.8, 0.45, 71.0, Waveform::Sine)
                        .gliding_to(67.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Shadow / intercept / maturation: one
        // churr answered higher; climbs with tally.
        1 => vec![
            Note::new(0.0, 0.3, 60.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(64.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.3, 0.45, 67.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(72.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Scatter / torpor: a churr that stops as
        // the bandit goes up the tree.
        2 => vec![
            Note::new(0.0, 0.25, 66.0 - tier, Waveform::Sine)
                .gliding_to(57.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.25, 0.5, 52.0, Waveform::Sine)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Washing: soft splashes, down-up-down.
        4 => vec![
            Note::new(0.0, 0.3, 72.0, Waveform::Sine)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.35, 0.3, 69.0, Waveform::Sine)
                .gliding_to(76.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.7, 0.4, 72.0, Waveform::Sine)
                .gliding_to(62.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Raid: a quick masked dash, rising.
        5 => vec![
            Note::new(0.0, 0.2, 57.0, Waveform::Sine)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.2, 0.2, 64.0, Waveform::Sine)
                .gliding_to(71.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.4, 0.4, 71.0, Waveform::Sine)
                .gliding_to(76.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Overlay toggled: one short churr.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.3, 64.0, Waveform::Sine)
                    .gliding_to(69.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05)]
            } else {
                vec![Note::new(0.0, 0.3, 64.0, Waveform::Sine)
                    .gliding_to(57.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05)]
            }
        },
    }
}

fn skunk_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Surfeit: soft stamps answering each other
        // across the meadow, more as the surfeit
        // grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.3, 57.0, Waveform::Sine)
                    .gliding_to(53.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.06),
                Note::new(0.22, 0.3, 60.0, Waveform::Sine)
                    .gliding_to(56.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.44, 0.4, 57.0, Waveform::Sine)
                    .gliding_to(62.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
            ];
            if detail >= 8 {
                notes.push(
                    Note::new(0.7, 0.4, 64.0, Waveform::Sine)
                        .gliding_to(60.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Escort / respect / maturation: one soft
        // stamp answered higher; climbs with tally.
        1 => vec![
            Note::new(0.0, 0.28, 55.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(59.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.28, 0.42, 62.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(67.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Stamp / torpor: two warning thumps, low
        // and final.
        2 => vec![
            Note::new(0.0, 0.18, 50.0 - tier / 2.0, Waveform::Sine)
                .gliding_to(43.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.07),
            Note::new(0.2, 0.18, 50.0 - tier / 2.0, Waveform::Sine)
                .gliding_to(43.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.07),
            Note::new(0.42, 0.45, 46.0, Waveform::Sine)
                .gliding_to(41.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Digging: soft grub scratches, down-up-down.
        4 => vec![
            Note::new(0.0, 0.26, 65.0, Waveform::Sine)
                .gliding_to(58.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.3, 0.26, 62.0, Waveform::Sine)
                .gliding_to(69.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.6, 0.36, 65.0, Waveform::Sine)
                .gliding_to(56.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Spray / musk: a hiss that falls away.
        5 => vec![
            Note::new(0.0, 0.5, 79.0, Waveform::Sine)
                .gliding_to(55.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.15, 0.6, 72.0, Waveform::Sine)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Overlay toggled: one short stamp.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.28, 57.0, Waveform::Sine)
                    .gliding_to(62.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05)]
            } else {
                vec![Note::new(0.0, 0.28, 57.0, Waveform::Sine)
                    .gliding_to(50.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05)]
            }
        },
    }
}

fn opossum_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Passel: soft chitters answering each
        // other across the thicket, more as the
        // passel grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.3, 57.0, Waveform::Sine)
                    .gliding_to(53.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.06),
                Note::new(0.22, 0.3, 60.0, Waveform::Sine)
                    .gliding_to(56.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.44, 0.4, 57.0, Waveform::Sine)
                    .gliding_to(62.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
            ];
            if detail >= 8 {
                notes.push(
                    Note::new(0.7, 0.4, 64.0, Waveform::Sine)
                        .gliding_to(60.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Vigil / maturation: one soft chitter
        // answered higher; climbs with tally.
        1 => vec![
            Note::new(0.0, 0.28, 55.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(59.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.28, 0.42, 62.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(67.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Feign / torpor / dropped: a collapse
        // thump, then held-breath silence.
        2 => vec![
            Note::new(0.0, 0.18, 50.0 - tier / 2.0, Waveform::Sine)
                .gliding_to(43.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.07),
            Note::new(0.2, 0.18, 50.0 - tier / 2.0, Waveform::Sine)
                .gliding_to(43.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.07),
            Note::new(0.42, 0.45, 46.0, Waveform::Sine)
                .gliding_to(41.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Snuffling / hanging: soft fruit snuffles,
        // down-up-down.
        4 => vec![
            Note::new(0.0, 0.26, 65.0, Waveform::Sine)
                .gliding_to(58.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.3, 0.26, 62.0, Waveform::Sine)
                .gliding_to(69.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.6, 0.36, 65.0, Waveform::Sine)
                .gliding_to(56.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Revival / scent: a breath let out,
        // rising as it ambles off.
        5 => vec![
            Note::new(0.0, 0.5, 79.0, Waveform::Sine)
                .gliding_to(55.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.15, 0.6, 72.0, Waveform::Sine)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Overlay toggled: one short chitter.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.28, 57.0, Waveform::Sine)
                    .gliding_to(62.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05)]
            } else {
                vec![Note::new(0.0, 0.28, 57.0, Waveform::Sine)
                    .gliding_to(50.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05)]
            }
        },
    }
}

fn porcupine_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Prickle: quill rattles answering each
        // other across the night woods, more as
        // the prickle grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.22, 64.0, Waveform::Triangle)
                    .gliding_to(60.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.18, 0.22, 68.0, Waveform::Triangle)
                    .gliding_to(64.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.36, 0.3, 64.0, Waveform::Triangle)
                    .gliding_to(70.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
            ];
            if detail >= 8 {
                notes.push(
                    Note::new(0.6, 0.34, 72.0, Waveform::Triangle)
                        .gliding_to(68.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Respect / escort / maturation: one soft
        // rattle answered higher; climbs with
        // tally.
        1 => vec![
            Note::new(0.0, 0.24, 60.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(64.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.055),
            Note::new(0.24, 0.38, 67.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(72.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Bristle / torpor / shed: a dry rattle
        // shaken twice, then stillness.
        2 => vec![
            Note::new(0.0, 0.14, 76.0 - tier / 2.0, Waveform::Triangle)
                .gliding_to(69.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.16, 0.14, 76.0 - tier / 2.0, Waveform::Triangle)
                .gliding_to(69.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.34, 0.4, 62.0, Waveform::Triangle)
                .gliding_to(57.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Gnawing: slow bark scrapes,
        // down-up-down.
        4 => vec![
            Note::new(0.0, 0.26, 52.0, Waveform::Triangle)
                .gliding_to(47.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.3, 0.26, 50.0, Waveform::Triangle)
                .gliding_to(55.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.6, 0.36, 52.0, Waveform::Triangle)
                .gliding_to(45.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Quills lowered / fresh quills: a rattle
        // settling, falling away.
        5 => vec![
            Note::new(0.0, 0.44, 74.0, Waveform::Triangle)
                .gliding_to(62.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.14, 0.54, 68.0, Waveform::Triangle)
                .gliding_to(55.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Overlay toggled: one short rattle.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.24, 64.0, Waveform::Triangle)
                    .gliding_to(69.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            } else {
                vec![Note::new(0.0, 0.24, 64.0, Waveform::Triangle)
                    .gliding_to(58.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            }
        },
    }
}

fn armadillo_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Roll: shell knocks answering each other
        // across the night ground, more as the
        // roll grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.22, 57.0, Waveform::Triangle)
                    .gliding_to(60.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.18, 0.22, 61.0, Waveform::Triangle)
                    .gliding_to(57.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.36, 0.3, 57.0, Waveform::Triangle)
                    .gliding_to(70.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
            ];
            if detail >= 8 {
                notes.push(
                    Note::new(0.6, 0.34, 65.0, Waveform::Triangle)
                        .gliding_to(61.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Respect / escort / maturation: one soft
        // knock answered higher; climbs with
        // tally.
        1 => vec![
            Note::new(0.0, 0.24, 60.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(57.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.055),
            Note::new(0.24, 0.38, 67.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(65.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Leap / rolled shut / torpor: a startled
        // knock twice, then the ball's stillness.
        2 => vec![
            Note::new(0.0, 0.14, 76.0 - tier / 2.0, Waveform::Triangle)
                .gliding_to(69.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.16, 0.14, 76.0 - tier / 2.0, Waveform::Triangle)
                .gliding_to(69.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.34, 0.4, 62.0, Waveform::Triangle)
                .gliding_to(57.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Digging: slow soil scrapes,
        // down-up-down.
        4 => vec![
            Note::new(0.0, 0.26, 52.0, Waveform::Triangle)
                .gliding_to(47.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.3, 0.26, 50.0, Waveform::Triangle)
                .gliding_to(55.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.6, 0.36, 52.0, Waveform::Triangle)
                .gliding_to(45.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Unrolled / burrow mouth: a knock
        // settling, falling away.
        5 => vec![
            Note::new(0.0, 0.44, 74.0, Waveform::Triangle)
                .gliding_to(62.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.14, 0.54, 61.0, Waveform::Triangle)
                .gliding_to(55.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Overlay toggled: one short knock.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.24, 57.0, Waveform::Triangle)
                    .gliding_to(69.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            } else {
                vec![Note::new(0.0, 0.24, 57.0, Waveform::Triangle)
                    .gliding_to(58.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            }
        },
    }
}

fn platypus_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Creek gathering: bill splashes
        // answering each other across the
        // water, more as the gathering grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.2, 62.0, Waveform::Sine)
                    .gliding_to(55.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.16, 0.2, 67.0, Waveform::Sine)
                    .gliding_to(59.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.32, 0.28, 62.0, Waveform::Sine)
                    .gliding_to(74.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
            ];
            if detail >= 6 {
                notes.push(
                    Note::new(0.54, 0.32, 70.0, Waveform::Sine)
                        .gliding_to(64.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Reading / escort / maturation: one
        // soft electric hum answered higher;
        // climbs with the tally.
        1 => vec![
            Note::new(0.0, 0.26, 65.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(69.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.24, 0.4, 72.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(76.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Splash-flee / spur / torpor: a sharp
        // splash twice, then the burrow's
        // stillness. The spur detail rides high.
        2 => vec![
            Note::new(0.0, 0.13, 79.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.15, 0.13, 79.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(60.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.32, 0.42, 55.0, Waveform::Sine)
                .gliding_to(50.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Diving / chewing: slow bill sweeps,
        // down-up-down through the creek bed.
        4 => vec![
            Note::new(0.0, 0.24, 57.0, Waveform::Sine)
                .gliding_to(50.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.28, 0.24, 54.0, Waveform::Sine)
                .gliding_to(60.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.56, 0.34, 57.0, Waveform::Sine)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Resurfaced / bank slide: a splash
        // settling, falling away.
        5 => vec![
            Note::new(0.0, 0.42, 76.0, Waveform::Sine)
                .gliding_to(65.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.14, 0.52, 64.0, Waveform::Sine)
                .gliding_to(57.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Overlay toggled: one short splash.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.24, 60.0, Waveform::Sine)
                    .gliding_to(72.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            } else {
                vec![Note::new(0.0, 0.24, 60.0, Waveform::Sine)
                    .gliding_to(61.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            }
        },
    }
}

fn pangolin_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Scent meeting: soft scale knocks
        // answering each other across the
        // night ground, more as it grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.18, 58.0, Waveform::Triangle)
                    .gliding_to(54.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.18, 0.18, 63.0, Waveform::Triangle)
                    .gliding_to(58.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.36, 0.26, 58.0, Waveform::Sine)
                    .gliding_to(70.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
            ];
            if detail >= 6 {
                notes.push(
                    Note::new(0.58, 0.3, 67.0, Waveform::Sine)
                        .gliding_to(62.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Guard / maturation: one low scale
        // knock answered higher; climbs with
        // the tally.
        1 => vec![
            Note::new(0.0, 0.24, 62.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(66.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.22, 0.38, 70.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(75.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Curl / torpor: scales clacking shut
        // twice, then the burrow's stillness.
        2 => vec![
            Note::new(0.0, 0.12, 76.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(62.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.14, 0.12, 74.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(58.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.3, 0.44, 52.0, Waveform::Sine)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Feeding: tongue flicks, quick and
        // sticky, into the mound.
        4 => vec![
            Note::new(0.0, 0.14, 66.0, Waveform::Sine)
                .gliding_to(72.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.16, 0.14, 64.0, Waveform::Sine)
                .gliding_to(70.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.32, 0.2, 62.0, Waveform::Sine)
                .gliding_to(56.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Uncurled / scent burrow: scales
        // settling open, falling away.
        5 => vec![
            Note::new(0.0, 0.4, 72.0, Waveform::Sine)
                .gliding_to(63.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.14, 0.5, 61.0, Waveform::Sine)
                .gliding_to(55.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Overlay toggled: one short knock.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.22, 58.0, Waveform::Triangle)
                    .gliding_to(70.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            } else {
                vec![Note::new(0.0, 0.22, 58.0, Waveform::Triangle)
                    .gliding_to(59.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            }
        },
    }
}

fn chameleon_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Canopy gathering: leaf rustles
        // answering each other across the
        // branches, more as it grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.18, 72.0, Waveform::Triangle)
                    .gliding_to(76.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.18, 0.18, 79.0, Waveform::Triangle)
                    .gliding_to(74.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
                Note::new(0.36, 0.26, 72.0, Waveform::Sine)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
            ];
            if detail >= 6 {
                notes.push(
                    Note::new(0.58, 0.3, 81.0, Waveform::Sine)
                        .gliding_to(76.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.035),
                );
            }
            notes
        },
        // Witnessed strike / maturation: one
        // tongue snap answered higher; climbs
        // with the tally.
        1 => vec![
            Note::new(0.0, 0.16, 76.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(88.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.18, 0.34, 84.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(89.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Flush / torpor: leaves bursting
        // twice, then the branch's stillness.
        2 => vec![
            Note::new(0.0, 0.12, 88.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(72.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.055),
            Note::new(0.14, 0.12, 84.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(68.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.3, 0.44, 60.0, Waveform::Sine)
                .gliding_to(56.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Tongue strike: one snap, faster than
        // the eye, into the swarm.
        4 => vec![
            Note::new(0.0, 0.1, 92.0, Waveform::Sine)
                .gliding_to(76.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.14, 0.16, 70.0, Waveform::Sine)
                .gliding_to(78.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
        ],
        // Settled / shed skin: colours easing
        // back into the leaves.
        5 => vec![
            Note::new(0.0, 0.4, 80.0, Waveform::Sine)
                .gliding_to(72.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.14, 0.5, 69.0, Waveform::Sine)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Overlay toggled: one short rustle.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.22, 72.0, Waveform::Triangle)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04)]
            } else {
                vec![Note::new(0.0, 0.22, 72.0, Waveform::Triangle)
                    .gliding_to(71.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04)]
            }
        },
    }
}

fn axolotl_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Pond gathering: soft blips
        // answering each other across the
        // still water, more as it grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.18, 60.0, Waveform::Triangle)
                    .gliding_to(64.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.18, 0.18, 79.0, Waveform::Triangle)
                    .gliding_to(74.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
                Note::new(0.36, 0.26, 60.0, Waveform::Sine)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
            ];
            if detail >= 6 {
                notes.push(
                    Note::new(0.58, 0.3, 81.0, Waveform::Sine)
                        .gliding_to(64.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.035),
                );
            }
            notes
        },
        // Witnessed gulp / regrowth /
        // maturation: one soft gulp answered
        // higher; climbs with the tally.
        1 => vec![
            Note::new(0.0, 0.16, 64.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(88.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.18, 0.34, 84.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(89.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Startle / torpor: a darting splash
        // twice, then the pond's stillness.
        2 => vec![
            Note::new(0.0, 0.12, 88.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(60.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.055),
            Note::new(0.14, 0.12, 84.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(68.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.3, 0.44, 60.0, Waveform::Sine)
                .gliding_to(56.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Gulp: one soft suction pop as the
        // bed goes down whole.
        4 => vec![
            Note::new(0.0, 0.1, 92.0, Waveform::Sine)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.14, 0.16, 70.0, Waveform::Sine)
                .gliding_to(78.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
        ],
        // Settled / trace: gills fanning back
        // out in the still water.
        5 => vec![
            Note::new(0.0, 0.4, 80.0, Waveform::Sine)
                .gliding_to(60.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.14, 0.5, 69.0, Waveform::Sine)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Overlay toggled: one short blip.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.22, 60.0, Waveform::Triangle)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04)]
            } else {
                vec![Note::new(0.0, 0.22, 60.0, Waveform::Triangle)
                    .gliding_to(71.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04)]
            }
        },
    }
}

fn capybara_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Herd gathering: low contact grunts
        // answering each other along the bank,
        // more voices as the herd grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.2, 45.0, Waveform::Triangle)
                    .gliding_to(48.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.2, 0.2, 52.0, Waveform::Triangle)
                    .gliding_to(50.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.4, 0.3, 45.0, Waveform::Sine)
                    .gliding_to(57.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
            ];
            if detail >= 6 {
                notes.push(
                    Note::new(0.62, 0.32, 55.0, Waveform::Sine)
                        .gliding_to(48.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Witnessed bout / maturation: one
        // contented grunt answered higher;
        // climbs with the tally.
        1 => vec![
            Note::new(0.0, 0.18, 50.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(62.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.055),
            Note::new(0.2, 0.36, 64.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(69.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
        ],
        // Alarm bark / bolt / torpor: a sharp
        // bark twice, then splashing stillness.
        2 => vec![
            Note::new(0.0, 0.1, 72.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(50.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.065),
            Note::new(0.12, 0.1, 70.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(52.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.28, 0.46, 48.0, Waveform::Sine)
                .gliding_to(43.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Bout / lawn thinned: grazing rustle,
        // one low grunt over the cropped grass.
        4 => vec![
            Note::new(0.0, 0.14, 55.0, Waveform::Sine)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.16, 0.2, 50.0, Waveform::Sine)
                .gliding_to(57.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Settled / bird / trace: a soft splash
        // and a bird's small answer.
        5 => vec![
            Note::new(0.0, 0.4, 60.0, Waveform::Sine)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.16, 0.3, 81.0, Waveform::Sine)
                .gliding_to(76.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
        ],
        // Overlay toggled: one short grunt.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.22, 48.0, Waveform::Triangle)
                    .gliding_to(64.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            } else {
                vec![Note::new(0.0, 0.22, 48.0, Waveform::Triangle)
                    .gliding_to(55.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            }
        },
    }
}

fn meerkat_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Mob gathering: sentinel contact
        // chirps answering each other across
        // the dry ground, more voices as the
        // mob grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.09, 86.0, Waveform::Sine)
                    .gliding_to(91.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
                Note::new(0.12, 0.09, 79.0, Waveform::Sine)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035),
                Note::new(0.24, 0.12, 88.0, Waveform::Triangle)
                    .gliding_to(93.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
            ];
            if detail >= 6 {
                notes.push(
                    Note::new(0.4, 0.12, 81.0, Waveform::Sine)
                        .gliding_to(86.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.032),
                );
            }
            notes
        },
        // Witnessed watch / maturation: one
        // bright chirp answered higher; climbs
        // with the tally.
        1 => vec![
            Note::new(0.0, 0.1, 84.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(91.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.14, 0.2, 93.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(98.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Typed alarm / bolt / siesta: the
        // sharp bark twice, then silence
        // underground.
        2 => vec![
            Note::new(0.0, 0.07, 96.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(74.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.055),
            Note::new(0.09, 0.07, 94.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(72.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.2, 0.4, 60.0, Waveform::Sine)
                .gliding_to(52.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
        ],
        // Watch / teaching / grub thinned:
        // a soft digging rustle under one
        // contact chirp.
        4 => vec![
            Note::new(0.0, 0.08, 82.0, Waveform::Sine)
                .gliding_to(86.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
            Note::new(0.12, 0.14, 64.0, Waveform::Sine)
                .gliding_to(58.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
        ],
        // Relief / emerged / diggings: a
        // sentinel hands over with two chirps.
        5 => vec![
            Note::new(0.0, 0.09, 88.0, Waveform::Sine)
                .gliding_to(84.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
            Note::new(0.13, 0.16, 91.0, Waveform::Triangle)
                .gliding_to(95.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.036),
        ],
        // Toggle and anything else: one chirp.
        _ => vec![
            Note::new(0.0, 0.12, 86.0 + tier, Waveform::Sine)
                .gliding_to(91.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
    }
}

fn kangaroo_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Mob gathering: soft contact grunts
        // across the grazing mob, more voices
        // as it grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.14, 55.0, Waveform::Sine)
                    .gliding_to(50.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
                Note::new(0.16, 0.14, 59.0, Waveform::Sine)
                    .gliding_to(54.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035),
                Note::new(0.32, 0.18, 52.0, Waveform::Triangle)
                    .gliding_to(48.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
            ];
            if detail >= 7 {
                notes.push(
                    Note::new(0.5, 0.18, 62.0, Waveform::Sine)
                        .gliding_to(57.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.032),
                );
            }
            notes
        },
        // Witnessed bout / maturation: two
        // grunts rising, the second higher;
        // climbs with the tally.
        1 => vec![
            Note::new(0.0, 0.14, 57.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(62.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.18, 0.26, 64.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(69.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Thump / bound / shade rest: one deep
        // foot-thump, then landing hops fading.
        2 => vec![
            Note::new(0.0, 0.2, 38.0, Waveform::Sine)
                .gliding_to(30.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
            Note::new(0.24, 0.12, 44.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(36.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.42, 0.12, 42.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(34.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
        ],
        // Bout / grass thinned: grappling
        // grunts over a soft kick thud.
        4 => vec![
            Note::new(0.0, 0.12, 50.0, Waveform::Sine)
                .gliding_to(46.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
            Note::new(0.15, 0.16, 41.0, Waveform::Triangle)
                .gliding_to(35.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Emerged / trail: a joey's soft chirp
        // answered by its mother.
        5 => vec![
            Note::new(0.0, 0.1, 72.0, Waveform::Sine)
                .gliding_to(76.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
            Note::new(0.14, 0.18, 55.0, Waveform::Sine)
                .gliding_to(59.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
        ],
        // Toggle and anything else: one grunt.
        _ => vec![
            Note::new(0.0, 0.16, 54.0 + tier, Waveform::Sine)
                .gliding_to(59.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
    }
}

fn wombat_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Warren gathering: soft contact
        // grunts across the grazers, more
        // voices as it grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.16, 50.0, Waveform::Sine)
                    .gliding_to(46.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
                Note::new(0.18, 0.16, 54.0, Waveform::Sine)
                    .gliding_to(50.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035),
                Note::new(0.36, 0.2, 47.0, Waveform::Triangle)
                    .gliding_to(43.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
            ];
            if detail >= 5 {
                notes.push(
                    Note::new(0.56, 0.2, 57.0, Waveform::Sine)
                        .gliding_to(53.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.032),
                );
            }
            notes
        },
        // Witnessed marking / maturation:
        // two grunts rising, the second
        // higher; climbs with the tally.
        1 => vec![
            Note::new(0.0, 0.16, 52.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(57.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.2, 0.28, 59.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(64.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Alarm dive / rump block / retreat:
        // a scramble of low thuds, then the
        // deep plug of the rump door.
        2 => vec![
            Note::new(0.0, 0.12, 44.0, Waveform::Triangle)
                .gliding_to(38.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.14, 0.12, 42.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(36.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.3, 0.3, 34.0, Waveform::Sine)
                .gliding_to(27.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.06),
        ],
        // Marking / root thinned: a digging
        // scrape over a soft grunt.
        4 => vec![
            Note::new(0.0, 0.14, 46.0, Waveform::Triangle)
                .gliding_to(41.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
            Note::new(0.17, 0.16, 39.0, Waveform::Sine)
                .gliding_to(34.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Emerged / re-emerged / diggings: a
        // joey's soft chirp answered low.
        5 => vec![
            Note::new(0.0, 0.1, 68.0, Waveform::Sine)
                .gliding_to(72.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
            Note::new(0.14, 0.2, 50.0, Waveform::Sine)
                .gliding_to(54.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
        ],
        // Toggle and anything else: one grunt.
        _ => vec![
            Note::new(0.0, 0.18, 49.0 + tier, Waveform::Sine)
                .gliding_to(54.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
    }
}

fn echidna_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Shuffle gathering: soft snuffles
        // across the mounds, more voices as
        // it grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.14, 54.0, Waveform::Sine)
                    .gliding_to(50.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
                Note::new(0.16, 0.14, 58.0, Waveform::Sine)
                    .gliding_to(54.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035),
                Note::new(0.32, 0.18, 51.0, Waveform::Triangle)
                    .gliding_to(47.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
            ];
            if detail >= 5 {
                notes.push(
                    Note::new(0.52, 0.18, 61.0, Waveform::Sine)
                        .gliding_to(57.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.032),
                );
            }
            notes
        },
        // Witnessed bout / maturation: the
        // tongue's rapid ticks resolving
        // into two snuffles rising.
        1 => vec![
            Note::new(0.0, 0.05, 76.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.07, 0.05, 79.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.14, 0.05, 82.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.24, 0.26, 57.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(62.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Curl / spine ball / shade / torpor:
        // a shuffle stopping, spines rising
        // in a low rustle, then stillness.
        2 => vec![
            Note::new(0.0, 0.12, 48.0, Waveform::Triangle)
                .gliding_to(42.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.14, 0.2, 44.0 - tier / 3.0, Waveform::Sine)
                .gliding_to(38.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Tearing / bout done / depleted: a
        // claw scrape over a soft snuffle,
        // tongue ticks trailing off.
        4 => vec![
            Note::new(0.0, 0.13, 50.0, Waveform::Triangle)
                .gliding_to(45.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
            Note::new(0.15, 0.05, 74.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.22, 0.05, 71.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Uncurled / emerged / dig pit: a
        // puggle's soft chirp answered by a
        // snuffle.
        5 => vec![
            Note::new(0.0, 0.1, 72.0, Waveform::Sine)
                .gliding_to(76.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
            Note::new(0.14, 0.2, 54.0, Waveform::Sine)
                .gliding_to(58.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
        ],
        // Toggle and anything else: one
        // snuffle.
        _ => vec![
            Note::new(0.0, 0.16, 53.0 + tier, Waveform::Sine)
                .gliding_to(58.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
    }
}

fn koala_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Canopy gathering / bellow: a deep
        // foghorn bellow, answered lower,
        // more voices as it grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.34, 36.0 + tier / 3.0, Waveform::Sine)
                    .gliding_to(33.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.38, 0.3, 39.0 + tier / 3.0, Waveform::Triangle)
                    .gliding_to(36.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.72, 0.36, 34.0 + tier / 3.0, Waveform::Sine)
                    .gliding_to(31.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.048),
            ];
            if detail >= 5 {
                notes.push(
                    Note::new(1.12, 0.3, 41.0, Waveform::Sine)
                        .gliding_to(38.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Witnessed bout / maturation: leaf
        // rustle resolving into a soft
        // bellow rising.
        1 => vec![
            Note::new(0.0, 0.08, 64.0 + tier / 2.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.1, 0.08, 67.0 + tier / 2.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.22, 0.3, 40.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(45.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Freeze / trunk hug / torpor: a
        // bellow cut off, leaves settling,
        // then stillness.
        2 => vec![
            Note::new(0.0, 0.16, 38.0, Waveform::Sine)
                .gliding_to(32.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.2, 0.24, 36.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(30.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Feeding / bout done / stripped /
        // marked: slow chews over leaf
        // rustle, trailing off.
        4 => vec![
            Note::new(0.0, 0.12, 52.0, Waveform::Triangle)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.036),
            Note::new(0.16, 0.12, 50.0, Waveform::Triangle)
                .gliding_to(46.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
            Note::new(0.32, 0.1, 62.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Thawed / emerged / litter: a joey's
        // soft squeak answered by a low
        // grunt.
        5 => vec![
            Note::new(0.0, 0.1, 70.0, Waveform::Sine)
                .gliding_to(74.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
            Note::new(0.14, 0.22, 40.0, Waveform::Sine)
                .gliding_to(44.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Toggle and anything else: one low
        // grunt.
        _ => vec![
            Note::new(0.0, 0.2, 39.0 + tier, Waveform::Sine)
                .gliding_to(43.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.042),
        ],
    }
}

fn bilby_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Warren gathering / grunt: soft
        // grunts answering across the dune,
        // more voices as it grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.16, 44.0 + tier / 3.0, Waveform::Sine)
                    .gliding_to(41.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.042),
                Note::new(0.2, 0.14, 47.0 + tier / 3.0, Waveform::Triangle)
                    .gliding_to(44.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.038),
                Note::new(0.4, 0.18, 42.0 + tier / 3.0, Waveform::Sine)
                    .gliding_to(39.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
            ];
            if detail >= 5 {
                notes.push(
                    Note::new(0.62, 0.14, 49.0, Waveform::Sine)
                        .gliding_to(46.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.034),
                );
            }
            notes
        },
        // Witnessed dig / maturation:
        // digging scratch resolving into a
        // soft grunt rising.
        1 => vec![
            Note::new(0.0, 0.06, 72.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(60.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.08, 0.06, 75.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(63.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.16, 0.06, 70.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(58.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.26, 0.24, 45.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(50.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.042),
        ],
        // Scatter / ear-flush / frost: a
        // grunt cut off, sand settling into
        // the burrow mouth, then stillness.
        2 => vec![
            Note::new(0.0, 0.12, 46.0, Waveform::Sine)
                .gliding_to(38.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.14, 0.2, 64.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
        ],
        // Digging / bout done / dug out /
        // burrow dug: scratch, scratch,
        // scratch — conical pits in sand.
        4 => vec![
            Note::new(0.0, 0.07, 74.0, Waveform::Triangle)
                .gliding_to(61.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
            Note::new(0.1, 0.07, 72.0, Waveform::Triangle)
                .gliding_to(59.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.2, 0.07, 76.0, Waveform::Triangle)
                .gliding_to(63.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.32, 0.12, 46.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Re-emerged / emerged / pit: a
        // joey's soft squeak answered by a
        // low grunt at the mouth.
        5 => vec![
            Note::new(0.0, 0.1, 72.0, Waveform::Sine)
                .gliding_to(76.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.14, 0.2, 44.0, Waveform::Sine)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
        ],
        // Toggle and anything else: one soft
        // grunt.
        _ => vec![
            Note::new(0.0, 0.18, 44.0 + tier, Waveform::Sine)
                .gliding_to(48.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
    }
}

fn quokka_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Thicket gathering / grin: soft
        // grins answering across the thicket,
        // more voices as it grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.16, 44.0 + tier / 3.0, Waveform::Sine)
                    .gliding_to(41.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.042),
                Note::new(0.2, 0.14, 47.0 + tier / 3.0, Waveform::Triangle)
                    .gliding_to(44.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.038),
                Note::new(0.4, 0.18, 42.0 + tier / 3.0, Waveform::Sine)
                    .gliding_to(39.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
            ];
            if detail >= 5 {
                notes.push(
                    Note::new(0.62, 0.14, 49.0, Waveform::Sine)
                        .gliding_to(46.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.034),
                );
            }
            notes
        },
        // Witnessed browse / maturation:
        // browsing scratch resolving into a
        // soft grin rising.
        1 => vec![
            Note::new(0.0, 0.06, 72.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(60.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.08, 0.06, 75.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(63.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.16, 0.06, 70.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(58.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.26, 0.24, 45.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(50.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.042),
        ],
        // Scatter / forearm-lick / frost: a
        // grin cut off, sand settling into
        // the shade hollow, then stillness.
        2 => vec![
            Note::new(0.0, 0.12, 46.0, Waveform::Sine)
                .gliding_to(38.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.14, 0.2, 64.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
        ],
        // Browsing / bout done / cropped out /
        // cover cropped: scratch, scratch,
        // scratch — conical pruned in sand.
        4 => vec![
            Note::new(0.0, 0.07, 74.0, Waveform::Triangle)
                .gliding_to(61.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
            Note::new(0.1, 0.07, 72.0, Waveform::Triangle)
                .gliding_to(59.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.2, 0.07, 76.0, Waveform::Triangle)
                .gliding_to(63.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.32, 0.12, 46.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Re-emerged / emerged / bite: a
        // joey's soft squeak answered by a
        // low grin at the mouth.
        5 => vec![
            Note::new(0.0, 0.1, 72.0, Waveform::Sine)
                .gliding_to(76.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.14, 0.2, 44.0, Waveform::Sine)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
        ],
        // Toggle and anything else: one soft
        // grin.
        _ => vec![
            Note::new(0.0, 0.18, 44.0 + tier, Waveform::Sine)
                .gliding_to(48.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
    }
}


fn sugar_glider_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Gathering / glide landed: contact calls
        // answering across the canopy over a soft
        // membrane whoosh, more voices as it grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.22, 58.0 + tier / 3.0, Waveform::Sine)
                    .gliding_to(50.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
                Note::new(0.18, 0.14, 62.0 + tier / 3.0, Waveform::Triangle)
                    .gliding_to(59.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.036),
                Note::new(0.36, 0.18, 55.0 + tier / 3.0, Waveform::Sine)
                    .gliding_to(52.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.038),
            ];
            if detail >= 5 {
                notes.push(
                    Note::new(0.56, 0.14, 65.0, Waveform::Sine)
                        .gliding_to(62.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.032),
                );
            }
            notes
        },
        // Witnessed bout / maturation: licking
        // ticks resolving into a call rising.
        1 => vec![
            Note::new(0.0, 0.06, 76.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(66.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.08, 0.06, 79.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(69.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.16, 0.06, 74.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(64.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.26, 0.24, 55.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(60.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Scatter / nest shade / frost torpor: a
        // call cut off, leaves settling, stillness.
        2 => vec![
            Note::new(0.0, 0.12, 56.0, Waveform::Sine)
                .gliding_to(46.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
            Note::new(0.14, 0.2, 68.0 - tier / 3.0, Waveform::Triangle)
                .gliding_to(52.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
        ],
        // Licking / bout done / tapped out / nest
        // lined / bark stripped: tick, tick, tick
        // at the sap, then a low call.
        4 => vec![
            Note::new(0.0, 0.07, 78.0, Waveform::Triangle)
                .gliding_to(67.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.1, 0.07, 76.0, Waveform::Triangle)
                .gliding_to(65.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.2, 0.07, 80.0, Waveform::Triangle)
                .gliding_to(69.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.32, 0.12, 54.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
        ],
        // Re-emerged / emerged / weeping sap: a
        // joey's soft squeak answered by a call.
        5 => vec![
            Note::new(0.0, 0.1, 76.0, Waveform::Sine)
                .gliding_to(80.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.14, 0.2, 52.0, Waveform::Sine)
                .gliding_to(56.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.036),
        ],
        // Toggle and anything else: one soft call.
        _ => vec![
            Note::new(0.0, 0.18, 54.0 + tier, Waveform::Sine)
                .gliding_to(58.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
        ],
    }
}

fn devil_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Gathering / display: the screech —
        // a harsh sawtooth shriek bending down,
        // answered by a second, higher one as
        // the mob grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.28, 71.0 + tier / 3.0, Waveform::Sawtooth)
                    .gliding_to(52.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.1, 0.22, 76.0 + tier / 3.0, Waveform::Square)
                    .gliding_to(58.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03),
            ];
            if detail >= 5 {
                notes.push(
                    Note::new(0.34, 0.3, 79.0, Waveform::Sawtooth)
                        .gliding_to(55.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Witnessed bout / maturation: crunch
        // cracks resolving into a satisfied
        // low growl rising.
        1 => vec![
            Note::new(0.0, 0.05, 88.0, Waveform::Noise)
                .gliding_to(60.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.09, 0.05, 84.0, Waveform::Noise)
                .gliding_to(58.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
            Note::new(0.2, 0.3, 41.0 + tier / 2.0, Waveform::Sawtooth)
                .gliding_to(48.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.042),
        ],
        // Scatter / yield / shade / huddle: a
        // screech cut off, claws scrabbling
        // for the dens, then stillness.
        2 => vec![
            Note::new(0.0, 0.14, 68.0, Waveform::Sawtooth)
                .gliding_to(44.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.16, 0.18, 60.0 - tier / 3.0, Waveform::Noise)
                .gliding_to(40.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
        ],
        // Feeding / bout done / clean bones /
        // carcass appeared: crunch, crunch,
        // crunch through bone, then the yawn —
        // a low growl opening wide.
        4 => vec![
            Note::new(0.0, 0.06, 90.0, Waveform::Noise)
                .gliding_to(62.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.042),
            Note::new(0.1, 0.06, 86.0, Waveform::Noise)
                .gliding_to(59.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.2, 0.06, 92.0, Waveform::Noise)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.32, 0.26, 38.0, Waveform::Sawtooth)
                .gliding_to(46.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.036),
        ],
        // Re-emerged / emerged / scent crossed:
        // a joey's soft chuff answered by a
        // short screech.
        5 => vec![
            Note::new(0.0, 0.1, 64.0, Waveform::Triangle)
                .gliding_to(58.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.14, 0.2, 72.0 + tier / 3.0, Waveform::Sawtooth)
                .gliding_to(56.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
        ],
        // Toggle and anything else: one short
        // screech.
        _ => vec![
            Note::new(0.0, 0.2, 66.0 + tier, Waveform::Sawtooth)
                .gliding_to(50.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
    }
}

fn numbat_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Gathering / listen: soft chuffs,
        // nose working, answered higher as the
        // drove grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.12, 58.0 + tier / 3.0, Waveform::Triangle)
                    .gliding_to(52.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035),
                Note::new(0.14, 0.1, 64.0 + tier / 3.0, Waveform::Triangle)
                    .gliding_to(57.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03),
            ];
            if detail >= 5 {
                notes.push(
                    Note::new(0.28, 0.14, 69.0, Waveform::Sine)
                        .gliding_to(62.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.032),
                );
            }
            notes
        },
        // Witnessed bout / maturation: tongue
        // ticks resolving into a satisfied
        // chuff rising.
        1 => vec![
            Note::new(0.0, 0.04, 92.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.07, 0.04, 95.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.14, 0.04, 98.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.24, 0.24, 55.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(62.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
        ],
        // Dash / yield / shade / basking: a
        // startled chuff and rustling dash for
        // the hollow log, then stillness.
        2 => vec![
            Note::new(0.0, 0.1, 66.0, Waveform::Triangle)
                .gliding_to(50.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.036),
            Note::new(0.12, 0.2, 72.0 - tier / 3.0, Waveform::Noise)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
        ],
        // Digging / breached / licking / bout
        // done / hollowed: foreclaw scrapes,
        // then rapid tongue ticks in the
        // gallery.
        4 => vec![
            Note::new(0.0, 0.09, 78.0, Waveform::Noise)
                .gliding_to(58.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
            Note::new(0.12, 0.09, 82.0, Waveform::Noise)
                .gliding_to(60.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.26, 0.04, 94.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.33, 0.04, 97.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.4, 0.04, 100.0, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
        ],
        // Re-emerged / emerged / scent crossed:
        // a joey's soft chuff answered by its
        // mother.
        5 => vec![
            Note::new(0.0, 0.09, 70.0, Waveform::Sine)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.12, 0.14, 60.0 + tier / 3.0, Waveform::Triangle)
                .gliding_to(55.0 + tier / 3.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
        ],
        // Toggle and anything else: one soft
        // chuff.
        _ => vec![
            Note::new(0.0, 0.14, 62.0 + tier, Waveform::Triangle)
                .gliding_to(56.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
        ],
    }
}

fn quoll_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Rendezvous / marking: chuffs traded
        // over the latrine, answered higher as
        // the claim grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.11, 62.0 + tier / 3.0, Waveform::Triangle)
                    .gliding_to(56.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.034),
                Note::new(0.13, 0.1, 68.0 + tier / 3.0, Waveform::Triangle)
                    .gliding_to(61.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03),
            ];
            if detail >= 5 {
                notes.push(
                    Note::new(0.26, 0.13, 73.0, Waveform::Sine)
                        .gliding_to(66.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.03),
                );
            }
            notes
        },
        // Witnessed kill / bout / maturation: a
        // hiss, the pounce thump, then a
        // satisfied chuff rising.
        1 => vec![
            Note::new(0.0, 0.09, 84.0, Waveform::Noise)
                .gliding_to(66.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.1, 0.12, 44.0, Waveform::Sine)
                .gliding_to(36.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.042),
            Note::new(0.26, 0.22, 58.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(65.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.036),
        ],
        // Flight / devil yield / miss: a
        // startled hiss and rustling flight for
        // the den, then stillness.
        2 => vec![
            Note::new(0.0, 0.12, 78.0, Waveform::Noise)
                .gliding_to(58.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
            Note::new(0.13, 0.18, 70.0 - tier / 3.0, Waveform::Noise)
                .gliding_to(46.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Stalk / carrion / found: low padded
        // steps, nose working the sign.
        4 => vec![
            Note::new(0.0, 0.08, 52.0, Waveform::Triangle)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.16, 0.08, 55.0, Waveform::Triangle)
                .gliding_to(50.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.32, 0.1, 66.0 + tier / 3.0, Waveform::Sine)
                .gliding_to(60.0 + tier / 3.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
        ],
        // Re-emerged / emerged / den-hop: a
        // joey's soft chuff answered by its
        // mother.
        5 => vec![
            Note::new(0.0, 0.09, 74.0, Waveform::Sine)
                .gliding_to(68.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.12, 0.14, 63.0 + tier / 3.0, Waveform::Triangle)
                .gliding_to(58.0 + tier / 3.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
        ],
        // Toggle and anything else: one soft
        // chuff.
        _ => vec![
            Note::new(0.0, 0.14, 65.0 + tier, Waveform::Triangle)
                .gliding_to(59.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
        ],
    }
}


fn bandicoot_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Rendezvous / pit-digging: snuffle
        // puffs traded over the pit field,
        // answered higher as the bloom grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.07, 70.0 + tier / 3.0, Waveform::Noise)
                    .gliding_to(58.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03),
                Note::new(0.1, 0.07, 76.0 + tier / 3.0, Waveform::Noise)
                    .gliding_to(63.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.027),
                Note::new(0.2, 0.09, 66.0 + tier / 3.0, Waveform::Triangle)
                    .gliding_to(60.0 + tier / 3.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.028),
            ];
            if detail >= 5 {
                notes.push(
                    Note::new(0.32, 0.12, 81.0, Waveform::Sine)
                        .gliding_to(74.0)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.027),
                );
            }
            notes
        },
        // Witnessed find / bout / maturation:
        // nose-dig scrapes, the grub thump,
        // then a satisfied grunt rising.
        1 => vec![
            Note::new(0.0, 0.06, 60.0, Waveform::Noise)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.08, 0.06, 57.0, Waveform::Noise)
                .gliding_to(46.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.17, 0.13, 41.0, Waveform::Sine)
                .gliding_to(34.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.042),
            Note::new(0.33, 0.2, 55.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(62.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
        ],
        // Flight / predator yield / empty dig:
        // a startled grunt and bounding rustle
        // for the nest, then stillness.
        2 => vec![
            Note::new(0.0, 0.1, 68.0, Waveform::Triangle)
                .gliding_to(52.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
            Note::new(0.12, 0.16, 74.0 - tier / 3.0, Waveform::Noise)
                .gliding_to(50.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.3, 0.12, 64.0, Waveform::Noise)
                .gliding_to(48.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.02),
        ],
        // Snuffle / fungi / found: soft nose
        // puffs, nose working the sign.
        4 => vec![
            Note::new(0.0, 0.06, 72.0, Waveform::Noise)
                .gliding_to(62.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.12, 0.06, 75.0, Waveform::Noise)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
            Note::new(0.24, 0.1, 69.0 + tier / 3.0, Waveform::Sine)
                .gliding_to(63.0 + tier / 3.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Re-emerged / emerged / litter trip: a
        // joey's soft grunt answered by its
        // mother through the litter.
        5 => vec![
            Note::new(0.0, 0.08, 79.0, Waveform::Sine)
                .gliding_to(72.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
            Note::new(0.11, 0.13, 60.0 + tier / 3.0, Waveform::Triangle)
                .gliding_to(55.0 + tier / 3.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.027),
        ],
        // Toggle and anything else: one soft
        // snuffle-grunt.
        _ => vec![
            Note::new(0.0, 0.07, 71.0 + tier, Waveform::Noise)
                .gliding_to(60.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.1, 0.12, 58.0 + tier, Waveform::Triangle)
                .gliding_to(53.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
        ],
    }
}

fn cricket_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Chorus: chirps answering each other across
        // the warm grass, more of them as the chorus
        // grows, pitched where crickets actually sing.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.12, 93.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.16, 0.12, 93.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.32, 0.12, 96.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.48, 0.14, 91.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
            ];
            if detail >= 8 {
                notes.push(
                    Note::new(0.64, 0.14, 98.0, Waveform::Sine)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Listen / first song: one clear chirp,
        // answered a little higher; climbs with
        // the tally.
        1 => vec![
            Note::new(0.0, 0.14, 88.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.055),
            Note::new(0.2, 0.14, 88.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.4, 0.2, 93.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Hush / silence: a chirp cut off mid-pulse.
        2 => vec![
            Note::new(0.0, 0.08, 91.0 - tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.3, 0.25, 79.0, Waveform::Sine)
                .gliding_to(74.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
        ],
        // Overlay toggled: one short chirp, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.14, 93.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            } else {
                vec![Note::new(0.0, 0.14, 86.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            }
        },
    }
}

fn owl_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Parliament: stoops answering each other across
        // the warm grass, more of them as the parliament
        // grows, pitched where owls actually hunt.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.12, 52.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.16, 0.12, 52.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.32, 0.12, 55.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.48, 0.14, 50.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
            ];
            if detail >= 8 {
                notes.push(
                    Note::new(0.64, 0.14, 57.0, Waveform::Sine)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.04),
                );
            }
            notes
        },
        // Watch / first shadow: one clear hoot,
        // answered a little higher; climbs with
        // the tally.
        1 => vec![
            Note::new(0.0, 0.14, 52.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.055),
            Note::new(0.2, 0.14, 52.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.4, 0.2, 52.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
        ],
        // Flush / silence: a hoot cut off mid-pulse.
        2 => vec![
            Note::new(0.0, 0.08, 50.0 - tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.3, 0.25, 45.0, Waveform::Sine)
                .gliding_to(40.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
        ],
        // Overlay toggled: one short hoot, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.14, 52.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            } else {
                vec![Note::new(0.0, 0.14, 48.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045)]
            }
        },
    }
}

fn deer_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Herd: a low roar under answering barks,
        // more of them as the herd grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.3, 38.0, Waveform::Sine)
                    .gliding_to(34.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.18, 0.1, 58.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.36, 0.1, 62.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
                Note::new(0.54, 0.12, 55.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
            ];
            if detail >= 8 {
                notes.push(
                    Note::new(0.72, 0.12, 66.0, Waveform::Sine)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.035),
                );
            }
            notes
        },
        // Company / joining: one soft bark, answered
        // a little higher; climbs with the tally.
        1 => vec![
            Note::new(0.0, 0.12, 55.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.18, 0.12, 58.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.36, 0.18, 52.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Startle / bedding: a bark cut off, hooves
        // fading into cover.
        2 => vec![
            Note::new(0.0, 0.08, 60.0 - tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.22, 0.25, 45.0, Waveform::Sine)
                .gliding_to(38.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
        ],
        // Overlay toggled: one short bark, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.12, 58.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04)]
            } else {
                vec![Note::new(0.0, 0.12, 50.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04)]
            }
        },
    }
}

fn fox_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Skulk: a scream over answering barks,
        // more of them as the skulk grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.28, 88.0, Waveform::Sine)
                    .gliding_to(80.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.16, 0.09, 72.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
                Note::new(0.32, 0.09, 66.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
                Note::new(0.48, 0.11, 76.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035),
            ];
            if detail >= 6 {
                notes.push(
                    Note::new(0.64, 0.11, 84.0, Waveform::Sine)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.03),
                );
            }
            notes
        },
        // Shadow / joining: one soft bark, answered
        // a little higher; climbs with the tally.
        1 => vec![
            Note::new(0.0, 0.1, 69.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.16, 0.1, 72.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.32, 0.16, 66.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
        ],
        // Bolt / denning: a bark cut off, paws
        // fading toward the earth.
        2 => vec![
            Note::new(0.0, 0.07, 78.0 - tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.2, 0.22, 60.0, Waveform::Sine)
                .gliding_to(52.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.025),
        ],
        // Overlay toggled: one short bark, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.1, 72.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035)]
            } else {
                vec![Note::new(0.0, 0.1, 64.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035)]
            }
        },
    }
}

fn rabbit_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Colony out: low thumps under a soft
        // patter, more of them as the colony grows.
        0 => {
            let mut notes = vec![
                Note::new(0.0, 0.12, 55.0, Waveform::Sine)
                    .gliding_to(48.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.05),
                Note::new(0.18, 0.1, 58.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.045),
                Note::new(0.36, 0.1, 62.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.04),
                Note::new(0.54, 0.14, 70.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035),
            ];
            if detail >= 8 {
                notes.push(
                    Note::new(0.72, 0.14, 76.0, Waveform::Sine)
                        .with_envelope(Envelope::PAD)
                        .with_gain(0.03),
                );
            }
            notes
        },
        // Stillness / joining: one soft thump,
        // answered a little higher; climbs with
        // the tally.
        1 => vec![
            Note::new(0.0, 0.1, 60.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.16, 0.1, 64.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.32, 0.16, 67.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
        ],
        // Bolt / underground: a thump cut off, paws
        // fading toward the warren.
        2 => vec![
            Note::new(0.0, 0.07, 66.0 - tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.2, 0.22, 52.0, Waveform::Sine)
                .gliding_to(45.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.025),
        ],
        // Overlay toggled: one short thump, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.1, 64.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035)]
            } else {
                vec![Note::new(0.0, 0.1, 57.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035)]
            }
        },
    }
}

fn trophic_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Harmony: the whole pyramid as one chord —
        // producers low, herbivores, mesopredators,
        // apex, and the decomposers closing under
        // it all, brighter as the balance climbs.
        0 => vec![
            Note::new(0.0, 0.5, 48.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.08, 0.45, 55.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.16, 0.4, 62.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.24, 0.35, 67.0 + tier / 3.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.32, 0.5, 43.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
        ],
        // Recovery / keystone / diversity peak: two
        // strands retied, the second higher.
        1 => vec![
            Note::new(0.0, 0.16, 57.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.18, 0.24, 64.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Fragile / scattered: the chord with its
        // middle missing, falling away.
        2 => vec![
            Note::new(0.0, 0.2, 62.0, Waveform::Sine)
                .gliding_to(55.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.22, 0.3, 48.0, Waveform::Sine)
                .gliding_to(41.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
        ],
        // Overlay toggled: one short strand, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.1, 65.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035)]
            } else {
                vec![Note::new(0.0, 0.1, 58.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035)]
            }
        },
    }
}


fn frost_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Crossing / glide / freeze-over: glassy
        // ticks skating upward, brighter the
        // longer the span.
        0 => vec![
            Note::new(0.0, 0.09, 76.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.07, 0.09, 81.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
            Note::new(0.14, 0.16, 88.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.036),
        ],
        // Creak / refreeze: one bending tick, the
        // pitch sagging as the crack deepens; a
        // refreeze (detail 8) lands steadier.
        1 => vec![
            Note::new(0.0, 0.14, 84.0 - tier, Waveform::Triangle)
                .gliding_to(78.0 - tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.12, 0.1, 72.0 - tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
        ],
        // Breakthrough / thaw: the sheet gives,
        // then dark water.
        2 => vec![
            Note::new(0.0, 0.12, 88.0, Waveform::Triangle)
                .gliding_to(64.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.05),
            Note::new(0.1, 0.3, 45.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.16, 0.34, 38.0, Waveform::Sine)
                .gliding_to(33.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Overlay toggled: one short tick, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.1, 84.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035)]
            } else {
                vec![Note::new(0.0, 0.1, 76.0, Waveform::Sine)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035)]
            }
        },
    }
}


fn beaver_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Segment / dam / crossing: wooden knocks
        // climbing as the line grows.
        0 => vec![
            Note::new(0.0, 0.08, 52.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.09, 0.08, 57.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.18, 0.16, 64.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
        ],
        // Pond rose / stillness: slow water over
        // timber, one low contented note.
        1 => vec![
            Note::new(0.0, 0.22, 45.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(50.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.14, 0.18, 62.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
        ],
        // Breach / alarm: the tail-slap, then the
        // rush through the gap.
        2 => vec![
            Note::new(0.0, 0.07, 70.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.055),
            Note::new(0.06, 0.3, 42.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.12, 0.32, 36.0, Waveform::Sine)
                .gliding_to(31.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
        ],
        // Overlay toggled: one short knock, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.1, 60.0, Waveform::Triangle)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035)]
            } else {
                vec![Note::new(0.0, 0.1, 52.0, Waveform::Triangle)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.035)]
            }
        },
    }
}

fn aurora_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // First light / arc crossing: a slow
        // shimmering pad climbing with Kp or span.
        0 => vec![
            Note::new(0.0, 0.4, 57.0 + tier, Waveform::Sine)
                .gliding_to(64.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.12, 0.4, 69.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.24, 0.5, 76.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.022),
        ],
        // Witness / corona / veil: one held note,
        // bright for corona, dim for the veil.
        1 => vec![
            Note::new(0.0, 0.35, 62.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
            Note::new(0.1, 0.3, 74.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
        ],
        // Substorm / discharge: a swell that
        // breaks upward, rose over green.
        2 => vec![
            Note::new(0.0, 0.5, 45.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(57.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.045),
            Note::new(0.08, 0.45, 69.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(81.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.2, 0.4, 88.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.02),
        ],
        // Overlay toggled: one short shimmer, up
        // or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.18, 72.0, Waveform::Sine)
                    .gliding_to(79.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03)]
            } else {
                vec![Note::new(0.0, 0.18, 67.0, Waveform::Sine)
                    .gliding_to(60.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03)]
            }
        },
    }
}

fn badger_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Founding / emergence / dig / run: low
        // chuffs and a digging scrape, rising
        // with the tier.
        0 => vec![
            Note::new(0.0, 0.16, 41.0 + tier / 2.0, Waveform::Triangle)
                .with_envelope(Envelope::BASS)
                .with_gain(0.05),
            Note::new(0.1, 0.14, 48.0 + tier / 2.0, Waveform::Triangle)
                .with_envelope(Envelope::BASS)
                .with_gain(0.04),
            Note::new(0.2, 0.2, 55.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
        ],
        // Feast / witness / play / return: one
        // warm held note, brighter for cubs.
        1 => vec![
            Note::new(0.0, 0.3, 53.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.035),
            Note::new(0.09, 0.26, 65.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Alarm / ring complete: a bolt thump
        // that breaks upward, or a boundary
        // chord when the tour closes.
        2 => vec![
            Note::new(0.0, 0.22, 36.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::BASS)
                .with_gain(0.05),
            Note::new(0.06, 0.3, 50.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(62.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.16, 0.34, 74.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
        ],
        // Overlay toggled: one short chuff, up
        // or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.16, 57.0, Waveform::Triangle)
                    .gliding_to(64.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03)]
            } else {
                vec![Note::new(0.0, 0.16, 52.0, Waveform::Triangle)
                    .gliding_to(45.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03)]
            }
        },
    }
}

fn bat_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Founding / emergence / fledge / lane:
        // sonar chirps gliding down, higher with
        // the tier.
        0 => vec![
            Note::new(0.0, 0.1, 96.0 + tier, Waveform::Sine)
                .gliding_to(84.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.07, 0.1, 100.0 + tier, Waveform::Sine)
                .gliding_to(88.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.14, 0.14, 92.0 + tier, Waveform::Triangle)
                .gliding_to(80.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.022),
        ],
        // Feast / witness / echo-located / return:
        // a feeding buzz that resolves into one
        // warm held note.
        1 => vec![
            Note::new(0.0, 0.08, 98.0 + tier, Waveform::Sine)
                .gliding_to(90.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.06, 0.08, 102.0 + tier, Waveform::Sine)
                .gliding_to(94.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.14, 0.3, 74.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
        ],
        // Alarm / circuit complete: a scatter
        // flutter that breaks upward, or a sonar
        // chord when the circuit closes.
        2 => vec![
            Note::new(0.0, 0.16, 70.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::BASS)
                .with_gain(0.04),
            Note::new(0.05, 0.24, 88.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(104.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.14, 0.3, 98.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Overlay toggled: one short chirp, up
        // or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.12, 88.0, Waveform::Sine)
                    .gliding_to(100.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.028)]
            } else {
                vec![Note::new(0.0, 0.12, 96.0, Waveform::Sine)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.028)]
            }
        },
    }
}

fn otter_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Founding / romp / slide / weaning /
        // lane: soft chirps over water plips,
        // brighter with the tier.
        0 => vec![
            Note::new(0.0, 0.12, 72.0 + tier, Waveform::Triangle)
                .gliding_to(79.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.08, 0.1, 84.0 + tier, Waveform::Sine)
                .gliding_to(76.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
            Note::new(0.16, 0.16, 67.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Rain run / ice / witness / splashed /
        // return: plips that resolve into one
        // warm held note, like a head surfacing.
        1 => vec![
            Note::new(0.0, 0.09, 88.0 + tier, Waveform::Sine)
                .gliding_to(80.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.07, 0.09, 92.0 + tier, Waveform::Sine)
                .gliding_to(84.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.15, 0.3, 69.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
        ],
        // Alarm / circuit complete: a splash
        // scatter, or a bright chirp chord when
        // the circuit closes.
        2 => vec![
            Note::new(0.0, 0.18, 58.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::BASS)
                .with_gain(0.04),
            Note::new(0.05, 0.24, 76.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(88.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.14, 0.3, 84.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Overlay toggled: one short chirp, up
        // or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.12, 74.0, Waveform::Triangle)
                    .gliding_to(86.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.028)]
            } else {
                vec![Note::new(0.0, 0.12, 84.0, Waveform::Triangle)
                    .gliding_to(72.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.028)]
            }
        },
    }
}

fn wolf_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Founding / gather / takedown / weaning /
        // trail: short pack yips rising together.
        0 => vec![
            Note::new(0.0, 0.14, 62.0 + tier, Waveform::Triangle)
                .gliding_to(69.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.09, 0.12, 74.0 + tier, Waveform::Sine)
                .gliding_to(69.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
            Note::new(0.18, 0.2, 57.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Chorus / rival / witness / return: the
        // long howl — one voice rising, holding,
        // a second answering a fifth below.
        1 => vec![
            Note::new(0.0, 0.55, 65.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(77.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
            Note::new(0.16, 0.45, 58.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(70.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.34, 0.4, 53.0, Waveform::Triangle)
                .gliding_to(65.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.02),
        ],
        // Alarm / boundary complete: a scatter
        // bark, or a bright howl chord closing.
        2 => vec![
            Note::new(0.0, 0.18, 52.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::BASS)
                .with_gain(0.04),
            Note::new(0.05, 0.3, 69.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(81.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.16, 0.34, 76.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Overlay toggled: one short howl, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.22, 65.0, Waveform::Sine)
                    .gliding_to(77.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.028)]
            } else {
                vec![Note::new(0.0, 0.22, 77.0, Waveform::Sine)
                    .gliding_to(65.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.028)]
            }
        },
    }
}

fn lynx_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Founding / outing / kill / dispersal /
        // circuit: a short chuff, then a soft
        // descending pad-step figure.
        0 => vec![
            Note::new(0.0, 0.1, 58.0 + tier, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.022),
            Note::new(0.08, 0.16, 74.0 + tier, Waveform::Triangle)
                .gliding_to(67.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.2, 0.2, 62.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.022),
        ],
        // Patrol / cache / courtship / witness:
        // the soft yowl — one voice rising and
        // settling, a quieter answer below.
        1 => vec![
            Note::new(0.0, 0.4, 69.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(79.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.22, 0.34, 79.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(72.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.4, 0.3, 60.0, Waveform::Triangle)
                .gliding_to(67.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.018),
        ],
        // Alarm / raid / tour complete: a hiss
        // scatter, or a bright yowl closing.
        2 => vec![
            Note::new(0.0, 0.16, 66.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.036),
            Note::new(0.06, 0.28, 76.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(88.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.18, 0.32, 83.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
        ],
        // Overlay toggled: one short yowl, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.2, 69.0, Waveform::Sine)
                    .gliding_to(81.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.026)]
            } else {
                vec![Note::new(0.0, 0.2, 81.0, Waveform::Sine)
                    .gliding_to(69.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.026)]
            }
        },
    }
}

fn bear_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Founding / outing / catch / emergence:
        // a low huff, then a heavy pad-step
        // figure an octave under the lynx.
        0 => vec![
            Note::new(0.0, 0.14, 46.0 + tier, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.1, 0.22, 57.0 + tier, Waveform::Triangle)
                .gliding_to(50.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.26, 0.26, 45.0 + tier, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
        ],
        // Round / feeding / courtship / witness:
        // the deep grumble — one voice settling,
        // a quieter answer below.
        1 => vec![
            Note::new(0.0, 0.45, 52.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(47.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
            Note::new(0.24, 0.38, 47.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(54.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.44, 0.32, 40.0, Waveform::Triangle)
                .gliding_to(47.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.02),
        ],
        // Alarm / displacement / tour complete:
        // a woof scatter over a rising grumble.
        2 => vec![
            Note::new(0.0, 0.18, 50.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.042),
            Note::new(0.08, 0.3, 55.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(67.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.22, 0.34, 62.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Overlay toggled: one short huff, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.22, 52.0, Waveform::Sine)
                    .gliding_to(64.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03)]
            } else {
                vec![Note::new(0.0, 0.22, 64.0, Waveform::Sine)
                    .gliding_to(52.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03)]
            }
        },
    }
}

fn squirrel_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Founding / outing / gathered: a quick
        // chitter, three short bright notes.
        0 => vec![
            Note::new(0.0, 0.07, 88.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.08, 0.07, 93.0 + tier, Waveform::Triangle)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.16, 0.09, 86.0 + tier, Waveform::Sine)
                .gliding_to(79.0 + tier)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
        ],
        // Buried / retrieved / sprouted: a soft
        // digging patter under a settling note.
        1 => vec![
            Note::new(0.0, 0.1, 70.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.1, 0.1, 74.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
            Note::new(0.22, 0.24, 81.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(76.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
        ],
        // Alarm bark / scatter / theft: the sharp
        // bark itself, twice, tail flagging.
        2 => vec![
            Note::new(0.0, 0.09, 96.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.042),
            Note::new(0.12, 0.09, 98.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.24, 0.16, 89.0, Waveform::Triangle)
                .gliding_to(82.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Overlay toggled: one short chitter, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.16, 84.0, Waveform::Sine)
                    .gliding_to(96.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03)]
            } else {
                vec![Note::new(0.0, 0.16, 96.0, Waveform::Sine)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03)]
            }
        },
    }
}

fn mole_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Founding / shift / caught: a soft
        // scrabble underground, low and quick.
        0 => vec![
            Note::new(0.0, 0.08, 52.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.09, 0.08, 57.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.18, 0.14, 64.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(59.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Stored / hill / meal: soil patter
        // settling over a low warm note.
        1 => vec![
            Note::new(0.0, 0.1, 48.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.1, 0.1, 53.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.027),
            Note::new(0.22, 0.26, 60.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(55.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
        ],
        // Deep dive / flood / scatter: a dull
        // thud as the ridge stills, twice.
        2 => vec![
            Note::new(0.0, 0.12, 44.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.04),
            Note::new(0.14, 0.12, 41.0 + tier / 2.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
            Note::new(0.28, 0.2, 52.0, Waveform::Triangle)
                .gliding_to(46.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Overlay toggled: one short dig, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.16, 58.0, Waveform::Sine)
                    .gliding_to(70.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03)]
            } else {
                vec![Note::new(0.0, 0.16, 70.0, Waveform::Sine)
                    .gliding_to(58.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03)]
            }
        },
    }
}

fn crane_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Arrival / bugle / staging: a carrying
        // bugle call, two notes climbing.
        0 => vec![
            Note::new(0.0, 0.22, 74.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(79.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
            Note::new(0.24, 0.3, 81.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(76.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
        ],
        // Dance / feed / colts: a unison duet,
        // call and answer over soft wingbeats.
        1 => vec![
            Note::new(0.0, 0.16, 76.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(83.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.18, 0.16, 71.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(78.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.36, 0.12, 60.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.02),
        ],
        // Landed / witnessed / departed / flush:
        // the full bugle, bright and falling away.
        2 => vec![
            Note::new(0.0, 0.2, 79.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(86.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.038),
            Note::new(0.22, 0.24, 84.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(77.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
            Note::new(0.48, 0.34, 72.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(67.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Overlay toggled: one short bugle, up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.18, 72.0, Waveform::Triangle)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03)]
            } else {
                vec![Note::new(0.0, 0.18, 84.0, Waveform::Triangle)
                    .gliding_to(72.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.03)]
            }
        },
    }
}

fn weasel_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Founding / hunt / dive: a sharp
        // chitter, two quick notes.
        0 => vec![
            Note::new(0.0, 0.07, 88.0 + tier / 2.0, Waveform::Square)
                .with_envelope(Envelope::PAD)
                .with_gain(0.02),
            Note::new(0.09, 0.07, 93.0 + tier / 2.0, Waveform::Square)
                .with_envelope(Envelope::PAD)
                .with_gain(0.018),
            Note::new(0.18, 0.1, 64.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.016),
        ],
        // Dance / courtship / cache: a trilling
        // war-dance figure over bounding patter.
        1 => vec![
            Note::new(0.0, 0.08, 91.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(98.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.1, 0.08, 86.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(93.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
            Note::new(0.2, 0.08, 91.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(100.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.3, 0.12, 58.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.018),
        ],
        // Kill / witnessed / ermine: the bright
        // chitter, falling away satisfied.
        2 => vec![
            Note::new(0.0, 0.09, 95.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(102.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.11, 0.09, 90.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(97.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.22, 0.16, 79.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(72.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
        ],
        // Overlay toggled: one short chitter,
        // up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.12, 84.0, Waveform::Square)
                    .gliding_to(96.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.024)]
            } else {
                vec![Note::new(0.0, 0.12, 96.0, Waveform::Square)
                    .gliding_to(84.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.024)]
            }
        },
    }
}

fn boar_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Founding / rooting: a low grunt and
        // rooting snuffles in the soil.
        0 => vec![
            Note::new(0.0, 0.14, 45.0 + tier / 2.0, Waveform::Sawtooth)
                .gliding_to(41.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.16, 0.1, 52.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.02),
            Note::new(0.28, 0.12, 48.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.018),
        ],
        // Wallow / rub / piglets: a contented
        // grunt, piglet squeaks above it.
        1 => vec![
            Note::new(0.0, 0.16, 43.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(47.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.032),
            Note::new(0.18, 0.08, 88.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(95.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.02),
            Note::new(0.28, 0.08, 91.0 + tier / 2.0, Waveform::Sine)
                .gliding_to(84.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.018),
        ],
        // Charge / stand / rut: the squeal and
        // the rush of hooves.
        2 => vec![
            Note::new(0.0, 0.12, 74.0 + tier / 2.0, Waveform::Sawtooth)
                .gliding_to(86.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.036),
            Note::new(0.13, 0.18, 82.0 + tier / 2.0, Waveform::Sawtooth)
                .gliding_to(63.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.034),
            Note::new(0.2, 0.22, 40.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
        ],
        // Overlay toggled: one short grunt,
        // up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.12, 47.0, Waveform::Triangle)
                    .gliding_to(54.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.026)]
            } else {
                vec![Note::new(0.0, 0.12, 54.0, Waveform::Triangle)
                    .gliding_to(47.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.026)]
            }
        },
    }
}

fn ant_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Founding / column: stridulation
        // clicks over a soft patter of feet.
        0 => vec![
            Note::new(0.0, 0.05, 96.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.02),
            Note::new(0.07, 0.05, 101.0 + tier / 2.0, Waveform::Sine)
                .with_envelope(Envelope::PAD)
                .with_gain(0.018),
            Note::new(0.14, 0.09, 58.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.014),
        ],
        // Honeydew / seed sown / eclosed: a
        // contented rising chirp, twice.
        1 => vec![
            Note::new(0.0, 0.09, 88.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(96.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
            Note::new(0.12, 0.09, 92.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(100.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.022),
        ],
        // Alarm / flight: the swarm's hiss and
        // a high stridulated trill.
        2 => vec![
            Note::new(0.0, 0.2, 70.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.03, 0.07, 104.0 + tier / 2.0, Waveform::Sawtooth)
                .gliding_to(98.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
            Note::new(0.13, 0.07, 108.0 + tier / 2.0, Waveform::Sawtooth)
                .gliding_to(101.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.022),
        ],
        // Overlay toggled: one short click,
        // up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.07, 93.0, Waveform::Triangle)
                    .gliding_to(100.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.022)]
            } else {
                vec![Note::new(0.0, 0.07, 100.0, Waveform::Triangle)
                    .gliding_to(93.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.022)]
            }
        },
    }
}

fn heron_notes(moment: u8, detail: u8) -> Vec<Note> {
    let tier = f32::from(detail.min(15));
    match moment {
        // Founding / miss / ice: a low croak
        // over still water.
        0 => vec![
            Note::new(0.0, 0.16, 45.0 + tier / 2.0, Waveform::Sawtooth)
                .gliding_to(41.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.026),
            Note::new(0.18, 0.12, 43.0 + tier / 2.0, Waveform::Sawtooth)
                .gliding_to(40.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.02),
        ],
        // Mate / courtship / feeding: bill
        // clatter and a soft rising croak.
        1 => vec![
            Note::new(0.0, 0.05, 82.0 + tier / 2.0, Waveform::Square)
                .with_envelope(Envelope::PAD)
                .with_gain(0.018),
            Note::new(0.07, 0.05, 86.0 + tier / 2.0, Waveform::Square)
                .with_envelope(Envelope::PAD)
                .with_gain(0.018),
            Note::new(0.15, 0.14, 52.0 + tier / 2.0, Waveform::Triangle)
                .gliding_to(58.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.024),
        ],
        // Strike / alarm: wing whoosh and the
        // harsh flushed croak.
        2 => vec![
            Note::new(0.0, 0.22, 55.0, Waveform::Noise)
                .with_envelope(Envelope::PAD)
                .with_gain(0.03),
            Note::new(0.04, 0.18, 50.0 + tier / 2.0, Waveform::Sawtooth)
                .gliding_to(44.0 + tier / 2.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.028),
            Note::new(0.26, 0.14, 48.0 + tier / 2.0, Waveform::Sawtooth)
                .gliding_to(42.0)
                .with_envelope(Envelope::PAD)
                .with_gain(0.022),
        ],
        // Overlay toggled: one short clack,
        // up or down.
        _ => {
            if detail > 0 {
                vec![Note::new(0.0, 0.07, 76.0, Waveform::Triangle)
                    .gliding_to(83.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.022)]
            } else {
                vec![Note::new(0.0, 0.07, 83.0, Waveform::Triangle)
                    .gliding_to(76.0)
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.022)]
            }
        },
    }
}

/// Tempo tier crossed: a metronome pair that climbs and
/// tightens with the tier — Brisk ticks, Terminal rattles.
fn tempo_shift_notes(tier: u8) -> Vec<Note> {
    let tier = tier.clamp(1, 4);
    let root = f32::from(tier).mul_add(3.0, 62.0);
    let step = 0.16 - f32::from(tier) * 0.025;
    vec![
        Note::new(0.0, 0.09, root, Waveform::Square)
            .with_envelope(Envelope::BLIP)
            .with_gain(0.2),
        Note::new(step, 0.09, root + 7.0, Waveform::Square)
            .with_envelope(Envelope::BLIP)
            .with_gain(0.24),
        Note::new(step * 2.0, 0.16, root + 12.0, Waveform::Triangle)
            .gliding_to(root + 16.0)
            .with_envelope(Envelope::PLUCK)
            .with_gain(0.26),
    ]
}
