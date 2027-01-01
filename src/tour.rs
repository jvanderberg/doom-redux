//! A guided walk through the first episode: a new place every so often, with nobody home.

pub struct Stop {
    pub map: i32,
    /// Position and heading in degrees.
    pub at: [f32; 3],
    pub name: &'static str,
}

const fn stop(map: i32, x: f32, y: f32, angle: f32, name: &'static str) -> Stop {
    Stop { map, at: [x, y, angle], name }
}

// In playing order: the secret level comes after the third.
const STOPS: [Stop; 31] = [
    stop(1, 1056.0, -3616.0, 90.0, "Hangar entrance"),
    stop(1, 1712.0, -2144.0, 0.0, "Computer gallery"),
    stop(1, 2736.0, -4304.0, 0.0, "Behind the grille"),
    stop(1, 2912.0, -2816.0, 270.0, "Zigzag bridge"),
    stop(1, 2979.0, -3259.0, 246.0, "Down in the pit"),
    stop(2, -1664.0, 1792.0, 45.0, "Blue-lit control room"),
    stop(2, 1136.0, 352.0, 0.0, "Computer corridor"),
    stop(2, -1344.0, 1176.0, 90.0, "Poison tank"),
    stop(2, -576.0, 2432.0, 0.0, "Way out of the plant"),
    stop(3, -544.0, -1632.0, 0.0, "Refinery hall"),
    stop(3, -1640.0, -1950.0, 70.0, "Arc columns"),
    stop(3, -1176.0, -2816.0, 180.0, "Waste through the bars"),
    stop(3, -1744.0, -736.0, 270.0, "Open roof"),
    stop(3, -2176.0, -2096.0, 90.0, "Blue door"),
    stop(9, 96.0, 96.0, 0.0, "Military base yard"),
    stop(9, 2464.0, 552.0, 270.0, "Flooded courtyard"),
    stop(4, 160.0, 800.0, 225.0, "Round chamber"),
    stop(4, 736.0, 1824.0, 0.0, "Red-lamp hall"),
    stop(4, 1728.0, 1088.0, 270.0, "Skylight"),
    stop(5, -220.0, -520.0, 90.0, "Phobos Lab basin"),
    stop(5, -144.0, 1224.0, 270.0, "Waste canal"),
    stop(5, -1650.0, 785.0, 0.0, "Pillars in the waste"),
    stop(5, -480.0, 416.0, 90.0, "Bright tubes"),
    stop(6, -256.0, 2336.0, 0.0, "Candlelight"),
    stop(6, -280.0, 1408.0, 180.0, "Processing tank"),
    stop(6, 871.0, -216.0, 259.0, "Open reservoir"),
    stop(7, -256.0, -448.0, 0.0, "Long corridor"),
    stop(7, -484.0, -2200.0, 270.0, "Great tank"),
    stop(8, 160.0, -290.0, 20.0, "Barrel room"),
    stop(8, -480.0, 3260.0, 10.0, "Blood hall"),
    stop(8, -832.0, 2000.0, 90.0, "Under the mountains"),
];

/// Seconds at each stop unless told otherwise.
pub const STAY: f32 = 60.0;

pub struct Tour {
    stay: f32,
    left: f32,
    /// The stop we are at; none until the first one is due.
    current: Option<usize>,
    /// Stops visited so far.
    visits: u32,
}

impl Tour {
    pub fn new(stay: f32) -> Self {
        Self { stay, left: 0.0, current: None, visits: 0 }
    }

    /// The next place to go, once the stay here is over.
    pub fn step(&mut self, dt: f32) -> Option<&'static Stop> {
        self.left -= dt;
        (self.left <= 0.0).then(|| self.go(true))
    }

    /// Moves on, or back, at once.
    pub fn go(&mut self, forward: bool) -> &'static Stop {
        let n = STOPS.len();
        let next = self.current.map_or(0, |i| (i + if forward { 1 } else { n - 1 }) % n);
        self.current = Some(next);
        self.visits += 1;
        self.left = self.stay;
        &STOPS[next]
    }

    pub fn started(&self) -> bool {
        self.visits > 0
    }

    /// Whether this is no longer the first stop.
    pub fn moved_on(&self) -> bool {
        self.visits > 1
    }

    pub fn title(&self) -> String {
        self.current.map_or_else(String::new, |i| {
            let s = &STOPS[i];
            format!("  |  {}/{}  E1M{}  {}  |  N next, B back", i + 1, STOPS.len(), s.map, s.name)
        })
    }
}
