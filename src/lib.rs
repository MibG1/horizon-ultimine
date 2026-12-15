use mod_api::{
    self, Hooks, ServerHost, PlayerRef, BlockKey,
    ItemKey, GameMode, Text, Identifier,
    PlayerDestroyedBlockEvent, ServerTickEvent,
    ServerTickPhase, BlockDropsEvent, LevelHost, Flow,
};

use std::collections::{HashSet, VecDeque};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const DEFAULT_LIMIT: usize = 64;
const BLOCKS_PER_TICK: usize = 32;
const BLOCKS_PER_FOOD: usize = 16;
const MOD_ID: &str = "horizon_ultimine";
const CONFIG_FILE: &str = "horizon_ultimine-common.toml";
static LIMIT: AtomicUsize = AtomicUsize::new(DEFAULT_LIMIT);

struct MiningJob {
    player: PlayerRef,
    dimension: Identifier,
    origin: [i32; 3],
    block: BlockKey,
    tool: Option<ItemKey>,
    slot: usize,
    mode: usize,
    face: [i32; 3],
}

struct ActiveJob {
    job: MiningJob,
    remaining: VecDeque<[i32; 3]>,
    count: usize,
}

#[derive(Default)]
struct Mod {
    active: Mutex<Option<ActiveJob>>,
    pending: Mutex<Vec<MiningJob>>,
    collected_xp: Mutex<u32>,
    food_blocks: AtomicUsize,
    mining: AtomicBool,
    ultimine_down: AtomicBool,
    settings: Mutex<(String, String)>,
    mode: AtomicUsize,
    aim: Mutex<Option<([i32; 3], [i32; 3])>>,
    preview: Mutex<(usize, Vec<mod_api::WorldLine>)>,
    drop_target: Mutex<Option<([i32; 3], [i32; 3])>>,
}

fn held_tool(
    host: &dyn ServerHost,
    player: PlayerRef,
    slot: usize,
) -> Option<ItemKey> {
    player.inventory_slots(host)?
        .into_iter()
        .find(|(s, _)| *s as usize == slot)
        .map(|(_, stack)| stack.item())
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(
        &self,
        r: &mut dyn mod_api::Registrar,
        _: &mod_api::RegistrationContext,
    ) {
        r.register_key_mapping(
            mod_api::KeyRegistration::new("settings", "key.keyboard.f8")
                .label("Ultimine Settings")
                .context(mod_api::KeyConflictContext::InGame)
        );
        r.register_key_mapping(
            mod_api::KeyRegistration::new(
                "activate",
                "key.keyboard.grave.accent",
            )
            .label("Ultimine")
            .context(mod_api::KeyConflictContext::InGame)
        );
    }

    fn client_tick_pre(
        &self,
        host: &mut dyn mod_api::ClientHost,
        _: &mut mod_api::ClientTickPreEvent,
    ) {
        if host.playing() && host.consume_click(MOD_ID, "settings") {
            if host.mod_screen_open(MOD_ID) {
                if let Ok(mut ui) = self.settings.lock() {
                    *ui = (LIMIT.load(Ordering::Relaxed).to_string(), String::new());
                }
            }
        }
        let down = host.playing()
            && host.is_down("horizon_ultimine", "activate");

        self.ultimine_down.store(
            down,
            Ordering::Relaxed,
        );
        if let Ok(mut aim) = self.aim.lock() {
            *aim = if down { match host.crosshair_target() {
                Some(mod_api::CrosshairTarget::Block { pos, hit, .. }) => Some(([pos.x,pos.y,pos.z],hit.face)),
                _ => None,
            }} else { None };
        }
        let preview = if down { make_preview(host, self.mode.load(Ordering::Relaxed)) } else { (0, Vec::new()) };
        if let Ok(mut cache) = self.preview.lock() { *cache = preview; }

    }

    fn mouse_scrolling(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::MouseScrollingEvent) -> Flow {
        if !host.playing() || !host.is_down(MOD_ID, "activate") || event.modifiers & 1 == 0 { return Flow::Continue; }
        let step = event.accumulated[1];
        if step != 0 {
            let old = self.mode.load(Ordering::Relaxed) as i32;
            self.mode.store((old + step.rem_euclid(6)).rem_euclid(6) as usize, Ordering::Relaxed);
        }
        Flow::Cancel
    }

    fn submit_custom_geometry(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::SubmitCustomGeometryEvent<'_>) {
        if !host.playing() || !host.is_down(MOD_ID, "activate") { return; }
        if let Ok(cache) = self.preview.lock() {
            for batch in cache.1.chunks(256) {
                if event.draw.lines(batch).is_err() { break; }
            }
        }
    }

    fn gui_render_post(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::GuiRenderPostEvent<'_>) {
        if event.gui_hidden || !host.playing() || !host.is_down(MOD_ID, "activate") { return; }
        if let Ok(cache) = self.preview.lock() {
            let text = format!("{} | {}", MODES[self.mode.load(Ordering::Relaxed)], cache.0);
            let [w, h] = event.batch.size();
            let x = (w - event.batch.text_width(&text)) / 2.0;
            event.batch.text(&text, [x, h / 2.0 + 18.0], 0xFFFFFFFF, true);
        }
    }

    fn register_configs(&self, _: mod_api::HostSide, event: &mut mod_api::RegisterConfigsEvent<'_>) {
        event.configs.push(mod_api::Config::new(MOD_ID, mod_api::ConfigKind::Common, "max_blocks = 64\n"));
    }

    fn config_loading(&self, _: mod_api::HostSide, event: &mut mod_api::ConfigLoadingEvent<'_>) {
        load_limit(event.config);
    }

    fn config_reloading(&self, _: mod_api::HostSide, event: &mut mod_api::ConfigReloadingEvent<'_>) {
        load_limit(event.config);
    }

    fn screen_render_post(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) { return; }
        let Ok(ui) = self.settings.lock() else { return; };
        let [w,h] = event.draw.size();
        let x = w/2.0 - 120.0;
        let y = h/2.0 - 65.0;
        let d = &mut *event.draw;
        d.fill([0.0,0.0,w,h], 0xA0000000);
        d.fill([x,y,240.0,130.0], 0xFF202020);
        d.text("Ultimine - Settings", [x+12.0,y+10.0], 0xFFFFFFFF,true);
        d.text("Max blocks (1-512)", [x+12.0,y+28.0], 0xFFFFFFFF,true);
        d.fill([x+12.0,y+42.0,216.0,20.0], 0xFF777777);
        d.fill([x+13.0,y+43.0,214.0,18.0], 0xFF101010);
        d.text(&format!("{}|",ui.0), [x+17.0,y+48.0], 0xFFFFFFFF,true);
        d.fill([x+12.0,y+70.0,104.0,20.0], 0xFF355B35);
        d.fill([x+124.0,y+70.0,104.0,20.0], 0xFF505050);
        d.text("Save", [x+48.0,y+76.0], 0xFFFFFFFF,true);
        d.text("Reset to 64", [x+140.0,y+76.0], 0xFFFFFFFF,true);
        d.text(&ui.1, [x+12.0,y+98.0], 0xFFFFFFFF,true);
        d.text("Enter: save | Esc: close", [x+12.0,y+113.0], 0xFFBBBBBB,false);
    }

    fn screen_char_typed_pre(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::ScreenCharTypedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(MOD_ID) { return Flow::Continue; }
        if let Ok(mut ui) = self.settings.lock() {
            if event.c.is_ascii_digit() && ui.0.len() < 3 { ui.0.push(event.c); ui.1.clear(); }
        }
        Flow::Cancel
    }

    fn screen_key_pressed_pre(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::ScreenKeyPressedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(MOD_ID) { return Flow::Continue; }
        match event.key {
            "key.keyboard.escape" => return Flow::Continue,
            "key.keyboard.enter" | "key.keyboard.keypad.enter" => self.save_limit(host),
            "key.keyboard.backspace" => { if let Ok(mut ui) = self.settings.lock() { ui.0.pop(); } },
            "key.keyboard.delete" => { if let Ok(mut ui) = self.settings.lock() { ui.0.clear(); } },
            "key.keyboard.a" if event.modifiers & 2 != 0 => { if let Ok(mut ui) = self.settings.lock() { ui.0.clear(); } },
            _ => {},
        }
        Flow::Cancel
    }

    fn screen_mouse_button_pressed_pre(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(MOD_ID) { return Flow::Continue; }
        let [rx,ry,w,h] = event.screen.rect;
        let x = rx+w/2.0-120.0;
        let y = ry+h/2.0-65.0;
        let [mx,my] = event.screen.mouse;
        if event.button == 0 && my >= y+70.0 && my <= y+90.0 {
            if mx >= x+12.0 && mx <= x+116.0 { self.save_limit(host); }
            if mx >= x+124.0 && mx <= x+228.0 {
                if let Ok(mut ui) = self.settings.lock() { ui.0 = "64".into(); }
                self.save_limit(host);
            }
        }
        Flow::Cancel
    }

    fn block_drops(
        &self,
        _level: &dyn LevelHost,
        event: &mut BlockDropsEvent<'_>,
    ) -> Flow {
        if !self.mining.load(Ordering::Relaxed) {
            return Flow::Continue;
        }

        if let Ok(target) = self.drop_target.lock() {
            if let Some((source, origin)) = *target {
                if [event.pos.x, event.pos.y, event.pos.z] == source {
                    if let Ok(mut xp) = self.collected_xp.lock() {
                        *xp += event.experience;
                        event.experience = 0;
                    }
                    for drop in event.drops.iter_mut() {
                        drop.position = [
                            origin[0] as f64 + 0.5,
                            origin[1] as f64 + 0.5,
                            origin[2] as f64 + 0.5,
                        ];

                        drop.velocity = [0.0, 0.0, 0.0];
                    }
                }
            }
        }

        Flow::Continue
    }

    fn player_destroyed_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        if self.mining.load(Ordering::Relaxed) {
            return;
        }

        let Some(player) = host.players().acting_player() else {
            return;
        };

        if player.game_mode(host) != Some(GameMode::Survival) {
            return;
        }

        if !self.ultimine_down.load(Ordering::Relaxed) {
            return;
        }

        let Some(dimension) = player.dimension(host) else {
            return;
        };

        let Some(slot) = player.selected_slot(host) else {
            return;
        };

        let tool = held_tool(host, player, slot);
        if !player.food(host).is_some_and(|f| f.level > 0) { return; }

        if event.block_entity.is_some() {
            return;
        }

        let mode = self.mode.load(Ordering::Relaxed);
        let face = if mode == 0 { [0,0,1] } else {
            let Ok(aim) = self.aim.lock() else { return; };
            match *aim { Some((pos,face)) if pos == event.pos => face, _ => return }
        };
        if let Ok(mut pending) = self.pending.lock() {
            if !pending.is_empty() { return; }
            pending.push(MiningJob {
                player,
                dimension,
                origin: event.pos,
                block: event.state.block(),
                tool,
                slot, mode, face,
            });
        }
    }

    fn server_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ServerTickEvent<'_>,
    ) {
        if !matches!(
            event.phase,
            ServerTickPhase::ServerTickStart {
                world_running: true
            }
        ) {
            return;
        }

        let mut active = match self.active.lock() {
            Ok(mut active) => active.take(),
            Err(_) => return,
        };
        if active.is_none() {
            let job = match self.pending.lock() {
                Ok(mut pending) => pending.pop(),
                Err(_) => return,
            };
            let Some(job) = job else { return; };
            let player = job.player;
            if player.dimension(host) != Some(job.dimension.clone())
                || player.game_mode(host) != Some(GameMode::Survival)
                || player.selected_slot(host) != Some(job.slot)
                || held_tool(host, player, job.slot) != job.tool { return; }
            let Some(level) = player.level(host) else { return; };
            let limit = LIMIT.load(Ordering::Relaxed);
            let mut remaining = VecDeque::new();
            if job.mode == 0 {
                let mut visited = HashSet::from([job.origin]);
                let mut queue = VecDeque::from([job.origin]);
                'search: while let Some(pos) = queue.pop_front() {
                    for dx in -1..=1 { for dy in -1..=1 { for dz in -1..=1 {
                        if remaining.len() + 1 >= limit { break 'search; }
                        let next = [pos[0]+dx,pos[1]+dy,pos[2]+dz];
                        if !visited.insert(next) { continue; }
                        let Some(state) = level.block_state(host,next) else { continue; };
                        if state.block() != job.block { continue; }
                        remaining.push_back(next);
                        queue.push_back(next);
                    } } }
                }
            } else {
                remaining.extend(shape_positions(job.origin,job.face,job.mode,limit).into_iter().filter(|p| *p != job.origin));
            }
            // Charge the original break on the server tick, outside the break callback.
            self.charge_mined_block(host, player);
            active = Some(ActiveJob { job, remaining, count: 1 });
        }
        let Some(mut active) = active else { return; };
        let job = &active.job;
        let player = job.player;
        if player.dimension(host) != Some(job.dimension.clone())
            || player.game_mode(host) != Some(GameMode::Survival)
            || player.selected_slot(host) != Some(job.slot)
            || held_tool(host,player,job.slot) != job.tool {
            self.mining.store(false, Ordering::Relaxed);
            return;
        }
        let Some(level) = player.level(host) else {
            self.mining.store(false, Ordering::Relaxed);
            return;
        };
        self.mining.store(true, Ordering::Relaxed);
        for _ in 0..BLOCKS_PER_TICK {
            if !player.food(host).is_some_and(|f| f.level > 0) {
                active.remaining.clear();
                break;
            }
            if player.selected_slot(host) != Some(job.slot) || held_tool(host,player,job.slot) != job.tool {
                active.remaining.clear();
                break;
            }
            let Some(next) = active.remaining.pop_front() else { break; };
            let Some(state) = level.block_state(host,next) else { continue; };
            if state.block() != job.block { continue; }
            if let Ok(mut target) = self.drop_target.lock() { *target = Some((next,job.origin)); }
            let destroyed = player.destroy_block(host,next,false);
            if let Ok(mut target) = self.drop_target.lock() { *target = None; }
            if destroyed {
                active.count += 1;
                self.charge_mined_block(host, player);
            }
        }
        let xp = self.collected_xp.lock().map(|mut xp| std::mem::take(&mut *xp)).unwrap_or(0);
        if xp > 0 {
            let _ = level.award_experience(host,job.origin[0] as f64+0.5,job.origin[1] as f64+0.5,job.origin[2] as f64+0.5,xp);
        }
        if active.remaining.is_empty() {
            if active.count > 1 {
                let _ = player.action_bar(host,Text::literal(format!("Ultimine: {} blocks",active.count)));
            }
            self.mining.store(false, Ordering::Relaxed);
        } else if let Ok(mut slot) = self.active.lock() {
            *slot = Some(active);
        } else {
            self.mining.store(false, Ordering::Relaxed);
        }
    }
}

fn load_limit(config: &mod_api::ConfigFile) {
    if config.mod_id != MOD_ID || config.file != CONFIG_FILE { return; }
    for line in config.text.lines() {
        if let Some((key,value)) = line.split_once('=') {
            if key.trim() == "max_blocks" {
                if let Ok(n) = value.trim().parse::<usize>() {
                    if (1..=512).contains(&n) { LIMIT.store(n, Ordering::Relaxed); }
                }
            }
        }
    }
}

impl Mod {
    fn charge_mined_block(&self, host: &mut dyn ServerHost, player: PlayerRef) {
        let count = self.food_blocks.fetch_add(1, Ordering::Relaxed);
        if count % BLOCKS_PER_FOOD == BLOCKS_PER_FOOD - 1 {
            if let Some(food) = player.food(host) {
                let next = (food.level - 1).max(0);
                let _ = player.set_food_level(host, next);
                let _ = player.set_saturation(host, food.saturation.min(next as f32));
            }
        }
    }
    fn save_limit(&self, host: &dyn mod_api::ClientHost) {
        let Ok(mut ui) = self.settings.lock() else { return; };
        let Ok(n) = ui.0.parse::<usize>() else { ui.1 = "Enter a number from 1 to 512".into(); return; };
        if !(1..=512).contains(&n) { ui.1 = "Enter a number from 1 to 512".into(); return; }
        let Ok(path) = mod_api::ConfigPath::new(CONFIG_FILE) else { return; };
        match host.config_files().write(&path, format!("max_blocks = {n}\n").as_bytes()) {
            Ok(()) => { LIMIT.store(n, Ordering::Relaxed); ui.1 = format!("Saved: {n} blocks"); },
            Err(_) => { ui.1 = "Could not save configuration".into(); },
        }
    }
}

// Compute the selection once per client tick, not once per rendered frame.
fn make_preview(host: &dyn mod_api::ClientHost, mode: usize) -> (usize, Vec<mod_api::WorldLine>) {
    let Some(player) = host.local_player() else { return (0, Vec::new()); };
    if player.game_mode(host) != Some(GameMode::Survival) { return (0, Vec::new()); }
    let Some(level) = player.level(host) else { return (0, Vec::new()); };
    let Some(mod_api::CrosshairTarget::Block { pos, state, hit, .. }) = host.crosshair_target() else { return (0, Vec::new()); };
    if player.food(host).is_some_and(|f| f.level <= 0) { return (0, Vec::new()); }
    let limit = LIMIT.load(Ordering::Relaxed);
    let pos = [pos.x, pos.y, pos.z];
    let mut selected = vec![pos];
    let mut visited = HashSet::from([pos]);
    let mut queue = VecDeque::from([pos]);
    if mode == 0 {
    'search: while let Some(p) = queue.pop_front() {
        for dx in -1..=1 { for dy in -1..=1 { for dz in -1..=1 {
            if selected.len() >= limit { break 'search; }
            if dx == 0 && dy == 0 && dz == 0 { continue; }
            let n = [p[0]+dx,p[1]+dy,p[2]+dz];
            if !visited.insert(n) { continue; }
            let Some(other) = level.block_state(host,n) else { continue; };
            if other.block() != state.block() { continue; }
            selected.push(n); queue.push_back(n);
        } } }
    }
    } else {
        for n in shape_positions(pos, hit.face, mode, limit) {
            if n == pos { continue; }
            let Some(other) = level.block_state(host,n) else { continue; };
            if other.block() == state.block() { selected.push(n); }
        }
    }
    let mut edges = HashSet::new();
    for p in &selected {
        for axis in 0..3 {
            let a = (axis+1)%3; let b = (axis+2)%3;
            for i in 0..=1 { for j in 0..=1 {
                let mut start = *p; start[a]+=i; start[b]+=j;
                let mut end = start; end[axis]+=1;
                edges.insert((start,end));
            } }
        }
    }
    let lines = edges.into_iter().map(|(a,b)| mod_api::WorldLine::new(a.map(|v| v as f64), b.map(|v| v as f64), 0xFFFFFFFF, 1.5, mod_api::WorldDepth::ThroughWalls)).collect();
    (selected.len(), lines)
}

const MODES: [&str; 6] = ["Shapeless", "Small Tunnel", "Small Square", "Large Square", "Mining Tunnel", "Escape Tunnel"];
fn shape_positions(origin: [i32;3], face: [i32;3], mode: usize, limit: usize) -> Vec<[i32;3]> {
    let Some(axis) = face.iter().position(|v| v.abs() == 1) else { return vec![origin]; };
    let (u,v) = if axis == 1 { (0,2) } else { (if axis == 0 {2} else {0},1) };
    let mut out = vec![origin];
    if mode == 4 || mode == 5 {
        // Staircases require a horizontal direction; never turn into a vertical shaft.
        if axis == 1 { return out; }
        let rise = if mode == 5 { 1 } else { -1 };
        for d in 1..limit {
            let mut p = origin;
            p[axis] -= face[axis] * d as i32;
            p[1] += rise * d as i32;
            out.push(p);
        }
        return out;
    }
    let radius = if mode == 2 || mode == 3 { 1 } else { 0 };
    let depth = if mode == 2 { 1 } else { limit };
    for d in 0..depth {
        for a in -radius..=radius { for b in -radius..=radius {
            let mut p = origin;
            p[axis] -= face[axis] * d as i32;
            p[u] += a; p[v] += b;
            if p == origin { continue; }
            if out.len() >= limit { return out; }
            out.push(p);
        }}
    }
    out
}
