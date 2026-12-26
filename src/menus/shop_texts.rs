//! The texts of the shop and the black market, as the original has them. In them `[` starts bright
//! letters and `{` normal ones.
//!
//! A script took them from the original dr.exe, see doc/DEVELOPMENT.md.

pub type BoxText = [&'static str; 6]; // in the box at the top of the shop
pub type SponsorText = [&'static str; 10];

// From 0x447388 on.
#[rustfmt::skip]
pub static SPONSOR_WIN_STREAK_TEXTS: [SponsorText; 6] = [
    [
        "",
        "",
        "[Not too shabby, driver.",
        "",
        "[Your wild winning streak has earned",
        "[you an extra 600 bucks.{ But don't",
        "get cocky, those other wannabe",
        "victory hounds are going to zero",
        "right into your blazing taillights.",
        "And they want to get you bad.",
    ],
    [
        "",
        "",
        "[Not too shabby, driver.",
        "",
        "[Your wild winning streak has earned",
        "[you an extra 1,000 bucks.{ But don't",
        "get cocky, those other wannabe",
        "victory hounds are going to zero",
        "right into your blazing taillights.",
        "And they want to get you bad.",
    ],
    [
        "",
        "",
        "[Not too shabby, driver.",
        "",
        "[Your wild winning streak has earned",
        "[you an extra 2,000 bucks.{ But don't",
        "get cocky, those other wannabe",
        "victory hounds are going to zero",
        "right into your blazing taillights.",
        "And they want to get you bad.",
    ],
    [
        "",
        "",
        "[Not too shabby, driver.",
        "",
        "[Your wild winning streak has earned",
        "[you an extra 3,000 bucks.{ But don't",
        "get cocky, those other wannabe",
        "victory hounds are going to zero",
        "right into your blazing taillights.",
        "And they want to get you bad.",
    ],
    [
        "",
        "",
        "[Not too shabby, driver.",
        "",
        "[Your wild winning streak has earned",
        "[you an extra 4,000 bucks.{ But don't",
        "get cocky, those other wannabe",
        "victory hounds are going to zero",
        "right into your blazing taillights.",
        "And they want to get you bad.",
    ],
    [
        "",
        "",
        "[Not too shabby, driver.",
        "",
        "[Your wild winning streak has earned",
        "[you an extra 5,000 bucks.{ But don't",
        "get cocky, those other wannabe",
        "victory hounds are going to zero",
        "right into your blazing taillights.",
        "And they want to get you bad.",
    ],
];

// From 0x448648 on.
#[rustfmt::skip]
pub static SPONSOR_NO_PAINT_JOB_TEXTS: [SponsorText; 6] = [
    [
        "",
        "",
        "[Inconceivable, driver!",
        "",
        "It was a snowball's chance in hell.",
        "Through that blitzkrieg battle, and",
        "[not a shadow of a scratch on your",
        "[paint job.{ My bet was on you, and",
        "it paid me back big time. Here, [your",
        "[share{, [$350{. Go knock yourself out.",
    ],
    [
        "",
        "",
        "[Inconceivable, driver!",
        "",
        "It was a snowball's chance in hell.",
        "Through that blitzkrieg battle, and",
        "[not a shadow of a scratch on your",
        "[paint job.{ My bet was on you, and",
        "it paid me back big time. Here, [your",
        "[share{, [$750{. Go knock yourself out.",
    ],
    [
        "",
        "",
        "[Inconceivable, driver!",
        "",
        "It was a snowball's chance in hell.",
        "Through that blitzkrieg battle, and",
        "[not a shadow of a scratch on your",
        "[paint job.{ My bet was on you, and",
        "it paid me back big time. Here, [your",
        "[share{, [$1,500{. Go knock yourself out.",
    ],
    [
        "",
        "",
        "[Inconceivable, driver!",
        "",
        "It was a snowball's chance in hell.",
        "Through that blitzkrieg battle, and",
        "[not a shadow of a scratch on your",
        "[paint job.{ My bet was on you, and",
        "it paid me back big time. Here, [your",
        "[share, [$3,000{. Go knock yourself out.",
    ],
    [
        "",
        "",
        "[Inconceivable, driver!",
        "",
        "It was a snowball's chance in hell.",
        "Through that blitzkrieg battle, and",
        "[not a shadow of a scratch on your",
        "[paint job.{ My bet was on you, and",
        "it paid me back big time. Here, [your",
        "[share, [$4,500{. Go knock yourself out.",
    ],
    [
        "",
        "",
        "[Inconceivable, driver!",
        "",
        "It was a snowball's chance in hell.",
        "Through that blitzkrieg battle, and",
        "[not a shadow of a scratch on your",
        "[paint job.{ My bet was on you, and",
        "it paid me back big time. Here, [your",
        "[share, [$6,000{. Go knock yourself out.",
    ],
];

// From 0x449908 on.
#[rustfmt::skip]
pub static SPONSOR_ALL_CARS_CRASH_TEXTS: [SponsorText; 6] = [
    [
        "",
        "",
        "[I am one grateful reaper, driver.",
        "",
        "[More car corpses{ for my domain. You",
        "are my sweetest minion. Your dead-",
        "serious dedication has earned you",
        "a parking space among my horsemen.",
        "[A bonus of $600 to you{, horse-",
        "powered serial-auto-killer.",
    ],
    [
        "",
        "",
        "[I am one grateful reaper, driver.",
        "",
        "[More car corpses{ for my domain. You",
        "are my sweetest minion. Your dead-",
        "serious dedication has earned you",
        "a parking space among my horsemen.",
        "[A bonus of $1,000 to you{, horse-",
        "powered serial-auto-killer.",
    ],
    [
        "",
        "",
        "[I am one grateful reaper, driver.",
        "",
        "[More car corpses{ for my domain. You",
        "are my sweetest minion. Your dead-",
        "serious dedication has earned you",
        "a parking space among my horsemen.",
        "[A bonus of $2,000 to you{, horse-",
        "powered serial-auto-killer.",
    ],
    [
        "",
        "",
        "[I am one grateful reaper, driver.",
        "",
        "[More car corpses{ for my domain. You",
        "are my sweetest minion. Your dead-",
        "serious dedication has earned you",
        "a parking space among my horsemen.",
        "[A bonus of $3,000 to you{, horse-",
        "powered serial-auto-killer.",
    ],
    [
        "",
        "",
        "[I am one grateful reaper, driver.",
        "",
        "[More car corpses{ for my domain. You",
        "are my sweetest minion. Your dead-",
        "serious dedication has earned you",
        "a parking space among my horsemen.",
        "[A bonus of $4,000 to you{, horse-",
        "powered serial-auto-killer.",
    ],
    [
        "",
        "",
        "[I am one grateful reaper, driver.",
        "",
        "[More car corpses{ for my domain. You",
        "are my sweetest minion. Your dead-",
        "serious dedication has earned you",
        "a parking space among my horsemen.",
        "[A bonus of $5,000 to you{, horse-",
        "powered serial-auto-killer.",
    ],
];

// From 0x44DF60 on.
#[rustfmt::skip]
pub static CAR_TEXTS: [[BoxText; 3]; 6] = [
    [
        [
            "[Vagabond - Speed 55 mph",
            "",
            "Speed can be boosted to [60{ mph.",
            "Only [2{ tire and [1{ armor",
            "upgrades.",
            "",
        ],
        [
            "[Vagabond - Speed 55 mph",
            "",
            "Speed can be boosted to [60{ mph.",
            "A single revolver. Only [2{ tire",
            "and [1{ armor upgrades.",
            "",
        ],
        [
            "[Vagabond bought",
            "",
            "Face it, not the hottest thing",
            "around, but she'll get you there",
            "- on her own sweet time, is all.",
            "",
        ],
    ],
    [
        [
            "[Dervish - Speed 65 mph",
            "",
            "Can dance. Speed can be boosted",
            "to [75{ mph. Only [2{ tire and",
            "armor upgrades.",
            "",
        ],
        [
            "[Dervish - Speed 65 mph",
            "",
            "Can dance. Speed can be boosted",
            "to [75{ mph. Small guns. Only [2{",
            "tire and armor upgrades.",
            "",
        ],
        [
            "[Dervish bought",
            "",
            "Cybernetic roadwarrior, your car",
            "is your body. This here is not",
            "just any body; it is some body.",
            "",
        ],
    ],
    [
        [
            "[Sentinel - Speed 80 mph",
            "",
            "Vigilant. Speed can be boosted to",
            "[90{ mph. Just [3{ tire and [2{ armor",
            "upgrades.",
            "",
        ],
        [
            "[Sentinel - Speed 80 mph",
            "",
            "Vigilant. Speed can be boosted to",
            "[90{ mph. Medium guns. Just [3{ tire",
            "and [2{ armor upgrades.",
            "",
        ],
        [
            "[Sentinel bought",
            "",
            "This is just what you need to rise",
            "in the octane octave of this gas-",
            "pedal gospel.",
            "",
        ],
    ],
    [
        [
            "[Shrieker - Speed 90 mph",
            "",
            "Roaring. Speed can be boosted to",
            "[110{ mph. Up to [3{ tire & armor",
            "upgrades.",
            "",
        ],
        [
            "[Shrieker - Speed 90 mph",
            "",
            "Roaring. Speed can be boosted to",
            "[110{ mph. Heavy duty guns. Up to",
            "[3{ tire & armor upgrades.",
            "",
        ],
        [
            "[Shrieker bought",
            "",
            "A racing-car body that matches your",
            "hardened petrolhead soul in this",
            "exponentially accelerating equation.",
            "",
        ],
    ],
    [
        [
            "[Wraith - Speed 115 mph",
            "",
            "Supernatural. Speed can be boosted",
            "up to [130{ mph. Every tire fits. [3{",
            "armor upgrades.",
            "",
        ],
        [
            "[Wraith - Speed 115 mph",
            "",
            "Supernatural. Speed can be boosted",
            "to [130{ mph. Serious arsenal. Every",
            "tire fits. [3{ armor upgrades",
            "",
        ],
        [
            "[Wraith bought",
            "",
            "This, sweet driver, is the cherubim",
            "of cars. Only the archangel-",
            "automobile Deliverator shines above.",
            "",
        ],
    ],
    [
        [
            "[Deliverator - Speed 140 mph",
            "",
            "Supreme. Speed can be boosted to",
            "[160{ mph. Every tire & all armors",
            "fit.",
            "",
        ],
        [
            "[Deliverator - Speed 140 mph",
            "",
            "Supreme. Speed can be boosted to",
            "[160{ mph. Armageddon's armaments.",
            "Every tire & all armors fit.",
            "",
        ],
        [
            "[Deliverator bought",
            "",
            "Prince of the race! This is the",
            "best there is, the dream machine,",
            "the gold-honey chariot.",
            "",
        ],
    ],
];

// From 0x44E230 on.
#[rustfmt::skip]
pub static ENGINE_TEXTS: [[BoxText; 4]; 6] = [
    [
        [
            "[4 cylinder motor - Speed: [60 mph",
            "",
            "Sick of hearing your old spirit-",
            "burner moan in constant over-rev?",
            "This motor is the sweet solution.",
            "",
        ],
        [
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
        ],
        [
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
        ],
        [
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
        ],
    ],
    [
        [
            "[4 cylinder motor - Speed: [70 mph",
            "",
            "Sick of hearing your old spirit-",
            "burner moan in constant over-rev?",
            "This motor is the sweet solution.",
            "",
        ],
        [
            "[Enhanced 4 cylinder - Speed: [75 mph",
            "",
            "Feeding the beast with speed, got",
            "an unbearable need for speed? This",
            "is the remedy.",
            "",
        ],
        [
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
        ],
        [
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
        ],
    ],
    [
        [
            "[4 cylinder motor - Speed: [85 mph",
            "",
            "Sick of hearing your old spirit",
            "burner moan in constant over-rev?",
            "This motor is the sweet solution.",
            "",
        ],
        [
            "[Enhanced 4 cylinder - Speed: [90 mph",
            "",
            "Feeding the beast with speed, got",
            "an unbearable need for speed? This",
            "is the remedy.",
            "",
        ],
        [
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
        ],
        [
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
        ],
    ],
    [
        [
            "[4 cylinder motor - Speed: [100 mph",
            "",
            "Sick of hearing your old spirit-",
            "burner moan in constant over-rev?",
            "This motor is the sweet solution.",
            "",
        ],
        [
            "[Enhanced 4 cylinder - Speed: [105 mph",
            "",
            "Feeding the beast with speed, got",
            "an unbearable need for speed? This",
            "is the remedy.",
            "",
        ],
        [
            "[V6 Injection - Speed: [110 mph",
            "",
            "With this babe installed, be your",
            "destination hell or hallelujah,",
            "you'll get there so fast, so fast.",
            "",
        ],
        [
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
            "N/A",
        ],
    ],
    [
        [
            "[4 cylinder motor - Speed: [120 mph",
            "",
            "Sick of hearing your old spirit-",
            "burner moan in constant over-rev?",
            "This motor is the sweet solution.",
            "",
        ],
        [
            "[Enhanced 4 cylinder - Speed: [125 mph",
            "",
            "Feeding the beast with speed, got",
            "an unbearable need for speed? This",
            "is the remedy.",
            "",
        ],
        [
            "[V6 Injection - Speed: [130 mph",
            "",
            "With this babe installed, be your",
            "destination hell or hallelujah,",
            "you'll get there so fast, so fast.",
            "",
        ],
        [
            "[V8 Turbo Injection - Speed: [135 mph",
            "",
            "Definition of nirvana: riding that",
            "race with V8 TI. Next stop: no",
            "stop, never stop. ",
            "",
        ],
    ],
    [
        [
            "[4 cylinder motor - Speed: [145 mph",
            "",
            "Sick of hearing your old spirit-",
            "burner moan in constant over-rev?",
            "This motor is the sweet solution.",
            "",
        ],
        [
            "[Enhanced 4 cylinder - Speed: [150 mph",
            "",
            "Feeding the beast with speed, got",
            "an unbearable need for speed? This",
            "is the remedy.",
            "",
        ],
        [
            "[V6 Injection - Speed: [155 mph",
            "",
            "With this babe installed, be your",
            "destination hell or hallelujah,",
            "you'll get there so fast, so fast.",
            "",
        ],
        [
            "[V8 Turbo Injection - Speed: [160 mph",
            "",
            "Definition of nirvana: riding that",
            "race with V8 TI. Next stop: no",
            "stop, never stop. ",
            "",
        ],
    ],
];

// From 0x450AE8 on.
#[rustfmt::skip]
pub static NO_MORE_UPGRADES_TEXTS: [BoxText; 3] = [
    [
        "[NO MORE ENGINE UPGRADES",
        "",
        "You've got the most beastly motor",
        "monster this vehicle can carry.",
        "Hear its powerful & sublime sound.",
        "",
    ],
    [
        "[NO MORE TIRE UPGRADES",
        "",
        "You've got the best fat, sticky",
        "tires this vehicle can boast. You",
        "are in close touch with the road.",
        "",
    ],
    [
        "[NO MORE ARMOR UPGRADES",
        "",
        "You got the best shining knight's",
        "armor this warhorsepower chariot",
        "can carry to any road battle.",
        "",
    ],
];

// From 0x450DB8 on.
#[rustfmt::skip]
pub static ENGINE_BOUGHT_TEXTS: [BoxText; 4] = [
    [
        "[4 cylinder motor installed",
        "",
        "This engine genie will let you",
        "win. It will grant your boy racer",
        "wishes.",
        "",
    ],
    [
        "[Enhanced 4 cylinder installed",
        "",
        "Now any bitter regrets are in the",
        "past, just blurred, sweet street-",
        "lights speeding past fast.",
        "",
    ],
    [
        "[V6 Injection motor installed",
        "",
        "If speeding is the 8th deadly sin,",
        "with this babe under your hood,",
        "you are now past redemption.",
        "",
    ],
    [
        "[V8 Turbo Injection",
        "",
        "Gleaming pistons pumping in chorus",
        "with your hungry heart. This sweet",
        "symbiosis can cause addiction.",
        "",
    ],
];

// From 0x451178 on.
#[rustfmt::skip]
pub static TIRE_TEXTS: [BoxText; 4] = [
    [
        "[Trackmaster 155",
        "",
        "These wheels will let you do some",
        "rapid fire cornerings on that",
        "shimmering silver street.",
        "",
    ],
    [
        "[Roadrunner NS 175",
        "",
        "With these fat tires, you'll shoot",
        "from the starting-line like a",
        "blood lusting bullet.",
        "",
    ],
    [
        "[Slidestop 200",
        "",
        "These fat bottomed tires'll kiss",
        "the road like crazy, they just",
        "can't get enough. They're hot.",
        "",
    ],
    [
        "[Racer-X230",
        "",
        "Zorro's Zs were nothing. Carve",
        "your whole signature, to the",
        "rainbow-oiled road, doing 160.",
        "",
    ],
];

// From 0x451538 on.
#[rustfmt::skip]
pub static TIRE_BOUGHT_TEXTS: [BoxText; 4] = [
    [
        "[Trackmaster 155 bought",
        "",
        "Warp 9, Captain. No problems with",
        "traction now. The finish line,",
        "she's closing fast.",
        "",
    ],
    [
        "[Roadrunner NS 175 bought",
        "",
        "On these wheels, your vehicle",
        "starts like a nuclear blast, and",
        "stops you like a cardiac arrest.",
        "",
    ],
    [
        "[Slidestop 200 bought",
        "",
        "Now fast talk to that asphalt,",
        "motormouth. Time to make some",
        "beautiful automobile poetry.",
        "",
    ],
    [
        "[Racer-X230 bought",
        "",
        "Smart move, motorman. Now get out",
        "there, and do some dashing, dare-",
        "devilish damage.",
        "",
    ],
];

// From 0x4518F8 on.
#[rustfmt::skip]
pub static ARMOUR_TEXTS: [BoxText; 4] = [
    [
        "[Steel Triumph Plating",
        "",
        "Steel Triumph won't stop the hurt,",
        "but it just might keep you in one",
        "piece to the finish line.",
        "",
    ],
    [
        "[FerroChromium Armor",
        "",
        "What the rival guns give, this",
        "armor can take, but you'd better",
        "shoot back, there's a limit.",
        "",
    ],
    [
        "[Titanium Plating",
        "",
        "See this big gun; see this armor.",
        "[BANG!{ Now see the armor. Smile to",
        "your reflection. Looking good.",
        "",
    ],
    [
        "[Accesteel Armor",
        "",
        "All but the most extreme shots",
        "bounce off like hail on hard",
        "concrete.",
        "",
    ],
];

// From 0x451CB8 on.
#[rustfmt::skip]
pub static ARMOUR_BOUGHT_TEXTS: [BoxText; 4] = [
    [
        "[Steel Triumph bought",
        "",
        "Straight from the best R&D Labs,",
        "shielding Steel Triumph gives you",
        "that extra edge you crave.",
        "",
    ],
    [
        "[FerroChromium Armor",
        "",
        "Deflects bullets, and most other",
        "bad stuff that goes bang in the",
        "night, too.",
        "",
    ],
    [
        "[Titanium Plates installed",
        "",
        "Shiny hard stuff. No explosive can",
        "shadow its tanning radiance. Don't",
        "forget your shades!",
        "",
    ],
    [
        "[Accesteel Armor installed",
        "",
        "Not even a shell-shock serious",
        "bazooka can faze the cool mirror",
        "beauty of Accesteel.",
        "",
    ],
];

// From 0x452078 on.
#[rustfmt::skip]
pub static LOAN_OFFER_TEXTS: [BoxText; 5] = [
    [
        "[Borrow $12,000 - Pay $18,000",
        "",
        "With better gear you'd already be",
        "on the top, eh? So how does a",
        "short-term loan of [$12,000{ sound?",
        "",
    ],
    [
        "[Borrow $9,000 - Pay $13,500",
        "",
        "With better gear you'd already be",
        "on the top, eh? So how does a",
        "short-term loan of [$9,000{ sound?",
        "",
    ],
    [
        "[Borrow $6,000 - Pay $9,000",
        "",
        "With better gear you'd already be",
        "on the top, eh? So how does a",
        "short-term loan of [$6,000{ sound?",
        "",
    ],
    [
        "[Borrow $3,000 - Pay $4,500",
        "",
        "With better gear you'd already be",
        "on the top, eh? So how does a",
        "short-term loan of [$3,000{ sound?",
        "",
    ],
    [
        "[Borrow $1,500 - Pay $2,250",
        "",
        "With better gear you'd already be",
        "on the top, eh? So how does a",
        "short-term loan of [$1,500{ sound?",
        "",
    ],
];

// From 0x452528 on.
#[rustfmt::skip]
pub static LOAN_GRANTED_TEXTS: [BoxText; 5] = [
    [
        "[Loan of $12,000 granted.",
        "",
        "You have 3 races to pay me back the",
        "[$18,000{. Fair is fair [<GRIN>{.",
        "",
        "Press [ESC{ to go back to the shop.",
    ],
    [
        "[Loan of $9,000 granted.",
        "",
        "You have 3 races to pay me back the",
        "[$13,500{. Fair is fair [<GRIN>{.",
        "",
        "Press [ESC{ to go back to the shop.",
    ],
    [
        "[Loan of $6,000 granted.",
        "",
        "You have 3 races to pay me back the",
        "[$9,000{. Fair is fair [<GRIN>{.",
        "",
        "Press [ESC{ to go back to the shop.",
    ],
    [
        "[Loan of $3,000 granted.",
        "",
        "You have 3 races to pay me back the",
        "[$4,500{. Fair is fair [<GRIN>{.",
        "",
        "Press [ESC{ to go back to the shop.",
    ],
    [
        "[Loan of $1,500 granted.",
        "",
        "You have 3 races to pay me back the",
        "[$2,250{. Fair is fair [<GRIN>{.",
        "",
        "Press [ESC{ to go back to the shop.",
    ],
];

// From 0x4529D8 on.
#[rustfmt::skip]
pub static LOAN_DENIED_TEXT: BoxText = [
    "[Loan denied, Vagabond driver.",
    "",
    "This is a business, not a charity.",
    "We don't invest in unproven wild",
    "cards. So buzz off, bug.",
    "",
];

// From 0x452AC8 on.
#[rustfmt::skip]
pub static LOAN_DUE_TEXT: BoxText = [
    "[Pay back $",
    "",
    "Petrol brain, you owe me. You'd",
    "better be here to pay me back, or",
    "else we have nothing to discuss.",
    "",
];

// From 0x452BB8 on.
#[rustfmt::skip]
pub static LOAN_PAID_BACK_TEXT: BoxText = [
    "[Loan paid back.",
    "",
    "It's all here. I knew right from",
    "the start that I could trust you.",
    "Let's do this again anytime.",
    "",
];

// From 0x4533D8 on.
#[rustfmt::skip]
pub static GOODS_TEXTS: [BoxText; 4] = [
    [
        "[Mines",
        "",
        "Sow these seeds of destruction",
        "after a blind bend where headlight",
        "eyes are tire-smoke tired.",
        "",
    ],
    [
        "[Spiked Bumpers",
        "",
        "Nothing wakes you up like an enemy",
        "car, closing in to give you",
        "a sharp kiss with spiked bumpers.",
        "",
    ],
    [
        "[Rocket Fuel",
        "",
        "This nectar in the veins of your",
        "vehicle takes you right into",
        "orbit, real speedy like.",
        "",
    ],
    [
        "[Sabotage",
        "",
        "Do you have bad luck always riding",
        "shotgun? Time for that golden",
        "racer boy to get some. Right?",
        "",
    ],
];

// From 0x453798 on.
#[rustfmt::skip]
pub static NO_SABOTAGE_TEXT: BoxText = [
    "[No sabotage. No way.",
    "",
    "What? You crazy, man? Nobody",
    "touches the Adversary's auto-",
    "mobile and lives, nobody.",
    "",
];

// From 0x453888 on.
#[rustfmt::skip]
pub static OUT_OF_STOCK_TEXT: BoxText = [
    "[OUT OF STOCK",
    "",
    "Sorry, no can do. That's out of",
    "stock. Hold your horse(power)s",
    "till after the next race.",
    "",
];

// From 0x453A68 on.
#[rustfmt::skip]
pub static GOODS_BOUGHT_TEXTS: [BoxText; 4] = [
    [
        "[8 Mines loaded into your car",
        "",
        "Now those rival wheels will reap",
        "only burning engine death, and",
        "that road will be all yours.",
        "",
    ],
    [
        "[Spiked bumpers installed",
        "",
        "Now you are saying: 'Stay back or",
        "you sorry, you dead.' Now that's",
        "the attitude.",
        "",
    ],
    [
        "[Rocket Fuel bought",
        "",
        "Warning! We're talking 'bout a",
        "backdraft barbecue party here.",
        "[Using the fuel causes damage!{",
        "",
    ],
    [
        "[Sabotage in progress",
        "",
        "Sweet deal. Now your arch-racing-",
        "rival will tailslide down that",
        "vile road to wreckhood oblivion.",
        "",
    ],
];

// From 0x453E28 on.
#[rustfmt::skip]
pub static REPAIR_TEXTS: [BoxText; 12] = [
    [
        "[Repair",
        "",
        "This used to be a car, huh? Carry",
        "the rest of it in here & we'll see",
        "what can be done.",
        "",
    ],
    [
        "[Repair",
        "",
        "Sorry, this vehicle is gone for",
        "good... Just kidding. Medic, fast!",
        "We've got a driver in shock.",
        "",
    ],
    [
        "[Repair",
        "",
        "Don't tell me. You parked your car",
        "in a nuclear test zone? These",
        "holes need some gum, start chewing.",
        "",
    ],
    [
        "[Repair",
        "",
        "Who helped you tow this piece of",
        "junk over the finish line? No",
        "sweat, this can be fixed.",
        "",
    ],
    [
        "[Repair",
        "",
        "So. Your car's sorry ass got blown",
        "clean off. Acme glue will fix your",
        "mishap-ridden day at the races.",
        "",
    ],
    [
        "[Repair",
        "",
        "As Mr. Nukem sometimes puts it:",
        "'Uh-oh, that's gotta hurt.' This",
        "calls for a screwdriver & aspirin.",
        "",
    ],
    [
        "[Repair",
        "",
        "Your conveyance's methylated",
        "spirit receptacle has developed a",
        "chronic hernia, or something...",
        "",
    ],
    [
        "[Repair",
        "",
        "This is no time to rest in pieces.",
        "The race awaits! She'll be back on",
        "her wheels in no time.",
        "",
    ],
    [
        "[Repair",
        "",
        "Take five, driver. A straight &",
        "simple sledgehammer job here.",
        "These percussions, gotta love 'em.",
        "",
    ],
    [
        "[Repair",
        "",
        "Nothing a fresh paint-job can't",
        "fix. You'll be back on the track",
        "in a pit-stop minute.",
        "",
    ],
    [
        "[Repair",
        "",
        "Got your wax coat scratched? Want",
        "to be your shining best? Hey, what-",
        "ever lights up your dashboard.",
        "",
    ],
    [
        "[Repair",
        "",
        "Perfect is perfect. What ain't",
        "broken, can't be fixed. Come back",
        "after you've taken in some.",
        "",
    ],
];

// From 0x454968 on.
#[rustfmt::skip]
pub static LEAVE_SHOP_TO_RACE_TEXT: BoxText = [
    "[CONTINUE",
    "",
    "Exit the Shop and enter the Race",
    "Sign-Up.",
    "",
    "Press [Esc{ for previous menu",
];

// From 0x454A58 on.
#[rustfmt::skip]
pub static LEAVE_SHOP_TO_MARKET_TEXT: BoxText = [
    "[CONTINUE",
    "",
    "Exit the Shop and enter the",
    "Underground Market.",
    "",
    "Press [Esc{ for previous menu",
];

// From 0x454B48 on.
#[rustfmt::skip]
pub static LEAVE_MARKET_TEXT: BoxText = [
    "[CONTINUE",
    "",
    "Exit the Underground Market and",
    "enter the Race Sign-Up.",
    "",
    "Press [Esc{ for previous menu",
];
