use quill_book::words::{joined, lines, plain, root};
use std::sync::Arc;

const NEAR: usize = 1;
const GAP: usize = 5;
const MOST: usize = 10;
const LONGEST: usize = 400;
const WORDS: usize = 14;
const LEAST: usize = 4;
const OFTEN: usize = 4;
const MARKS: [char; 3] = ['"', '\u{201c}', '\u{201d}'];
const SMALL: [&str; 26] = [
    "a", "an", "the", "his", "her", "hers", "their", "my", "your", "our", "its", "he", "she",
    "they", "i", "you", "we", "it", "him", "them", "me", "us", "this", "that", "these", "those",
];

pub const FIRST: [&str; 148] = [
    "finger/fingers/fingertips/hand/thumb \u{2026} trace \u{2026} spine/back/neck/throat",
    "finger/fingers/fingertips/hand/thumb \u{2026} trace \u{2026} jaw/jawline/cheek/collarbone/lip",
    "finger/fingers/fingertips/hand/thumb \u{2026} trace \u{2026} skin/curve/line/arm/hip/thigh",
    "finger/fingers/fingertips \u{2026} dance \u{2026} skin/spine/back/arm/thigh",
    "trace/tracing/draw/drew/drawing \u{2026} circles/patterns",
    "trace \u{2026} contours",
    "shiver/shudder/tingle/chill/jolt \u{2026} spine",
    "shiver/shudder/tremor/jolt/thrill \u{2026} through \u{2026} body",
    "send/sent/sending \u{2026} shiver/shivers/jolt/jolts/sparks/tingles",
    "breath \u{2026} hitch/hitched/catch/caught/catching",
    "breath \u{2026} know/knew/known/realize/realise \u{2026} hold/holding/held",
    "hot/warm breath \u{2026} neck/ear/skin/cheek",
    "breath \u{2026} ghost/fan/tickle \u{2026} neck/ear/skin/cheek/lip",
    "breath/breathing \u{2026} ragged/shallow",
    "heart \u{2026} hammer/pound/thud/thunder/beat/beating \u{2026} chest/ribs/ears",
    "heart \u{2026} skip/skipped \u{2026} beat",
    "pulse/heart \u{2026} quicken/race",
    "barely/scarcely \u{2026} whisper",
    "voice \u{2026} husky/hoarse/velvet",
    "voice/eyes \u{2026} thick/heavy/dark \u{2026} desire/need/want/lust/hunger",
    "low growl/moan/rumble",
    "growl/moan/groan/gasp \u{2026} escape \u{2026} lips/throat",
    "eyes \u{2026} darken",
    "eyes/gaze \u{2026} smolder/smoulder/burn/burning/blaze",
    "eyes \u{2026} sparkle/glint/gleam/twinkle/glitter/dance \u{2026} mischief/amusement",
    "hungry/heated/intense gaze/eyes/look",
    "eyes/gaze \u{2026} lock/meet/met \u{2026} electric/spark/intensity",
    "drink/drank/drinking \u{2026} sight",
    "bite/bit/biting/chew/worry \u{2026} lip",
    "tuck \u{2026} strand/hair/lock/curl",
    "lips/mouth \u{2026} brush/graze \u{2026} ear/earlobe",
    "claim/capture \u{2026} lips/mouth",
    "lips/mouths \u{2026} crash",
    "tongue/tongues \u{2026} dance/tangle/battle",
    "dance \u{2026} tongues",
    "battle \u{2026} dominance",
    "trail \u{2026} kisses",
    "feather-light",
    "featherlight",
    "heat/warmth/desire/fire \u{2026} pool/coil/bloom/spread/unfurl \u{2026} belly/stomach/core/body/chest",
    "coil/knot \u{2026} belly/stomach/core",
    "fire \u{2026} veins",
    "skin \u{2026} ablaze/aflame/afire/fire",
    "nerve \u{2026} alight/fire/ending/endings",
    "electric/electricity/electrifying \u{2026} skin/touch/air/body",
    "spark/jolt/bolt \u{2026} electricity",
    "waves \u{2026} pleasure/ecstasy/desire",
    "body/bodies \u{2026} move/moving \u{2026} as one/rhythm/unison/sync",
    "body/bodies \u{2026} mold/mould/melt \u{2026} against/together/into",
    "arch \u{2026} into \u{2026} touch",
    "lost in \u{2026} moment/other/sensation",
    "time \u{2026} stand/stands/stood/stop/stopped/slow \u{2026} still/down",
    "world \u{2026} fall/fell/falls/melt/fade/drop/disappear \u{2026} away",
    "air \u{2026} thick/heavy/charged/crackle \u{2026} with",
    "tension \u{2026} thick/palpable/crackle/hang/hung",
    "mix/mixture/blend \u{2026} desire/fear/excitement/anticipation/pleasure/awe/longing/need/relief",
    "help but",
    "testament to",
    "ministrations",
    "explore/exploring \u{2026} inch/body/curves",
    "every inch \u{2026} body/skin/him/her",
    "ghost of \u{2026} smile",
    "smile/smirk/grin \u{2026} tug/play/dance/ghost \u{2026} lips/mouth/corner/corners",
    "corner/corners \u{2026} mouth/lips \u{2026} twitch/curl/tug/quirk",
    "knuckles \u{2026} white",
    "chest \u{2026} rise/rising/rose \u{2026} fall/falling/fell",
    "intoxicating",
    "moth \u{2026} flame",
    "something uniquely/distinctly/purely/entirely",
    "primal/carnal/raw \u{2026} need/desire/hunger/instinct",
    "undeniable \u{2026} attraction/pull/desire/chemistry",
    "sweet release",
    "edge/brink \u{2026} bliss/ecstasy/release",
    "peak/height/heights \u{2026} pleasure/ecstasy/passion",
    "anticipation \u{2026} build/hang/hung/thick",
    "unspoken \u{2026} promise/tension/words",
    "something warmer/darker/deeper/sweeter/primal",
    "like \u{2026} prayer/promise/question/benediction",
    "ending \u{2026} beginning",
    "stolen glances",
    "break/breaks/broke/broken \u{2026} silence/quiet",
    "rest of the world",
    "world outside",
    "neither \u{2026} look/looks/looked/pull/pulls/pulled away",
    "foreheads \u{2026} together",
    "swallow \u{2026} hard",
    "shadows \u{2026} dance/danced/dancing",
    "hang/hung \u{2026} air",
    "hang/hung \u{2026} between",
    "dust motes",
    "heart \u{2026} hammer/hammering/pound/pounding/race/racing",
    "voice \u{2026} steady \u{2026} despite",
    "voice/tone/face \u{2026} carefully/studiously/deliberately \u{2026} neutral/even/blank",
    "expression/face \u{2026} unreadable",
    "eyes \u{2026} narrow/narrowed/narrowing",
    "jaw \u{2026} tighten/clench/clenched",
    "lie \u{2026} come/came/slip/slid \u{2026} easily/easy/easier/smooth/smoothly",
    "flicker \u{2026} something/emotion/fear/recognition \u{2026} eyes/face",
    "silence \u{2026} stretch/stretched/stretches",
    "speak/spoke \u{2026} volumes",
    "eyes/gaze \u{2026} fill \u{2026} with \u{2026} tears/concern/worry/determination/questions/gratitude/guilt/sorrow/sadness/grief/fear/curiosity/emotion",
    "eyes/gaze \u{2026} reflect/mirror",
    "determination/resolve \u{2026} eyes/voice/face/harden/hardened/unbroken",
    "jaw \u{2026} set",
    "square \u{2026} jaw/shoulders",
    "blood \u{2026} turn/run/ran/freeze/froze \u{2026} ice/cold/veins",
    "heart \u{2026} leap/leapt/lurch/sink/sank/swell/ache",
    "pulse \u{2026} echo/drum/drumbeat",
    "feeling/sense/wave/calm/relief/dread/peace \u{2026} wash \u{2026} over",
    "sense/feeling \u{2026} unease/dread/foreboding/calm/urgency/purpose/rightness/belonging/peace",
    "wave/surge/rush/pang/twinge/stab/flicker/glimmer \u{2026} panic/relief/fear/hope/guilt/longing/dread/anger/jealousy/sadness/grief",
    "weight of \u{2026} secrets/guilt/loss/grief/past/silence/regret/regrets/responsibility/words/world/truth/burden/decision",
    "weigh/hang/hung \u{2026} heavy/heavily",
    "heavy with \u{2026} secrets/tears/tension/words/meaning",
    "silence/air \u{2026} oppressive/deafening/suffocating",
    "fraught with",
    "stone unturned",
    "barely/scarcely audible",
    "threaten \u{2026} consume/overwhelm/engulf/swallow/spill/drown",
    "secrets \u{2026} lie/lay/lurk/buried/untold",
    "like \u{2026} halo",
    "fiber/fibre \u{2026} being",
    "mind \u{2026} race/reel/whirl",
    "steel \u{2026} himself/herself/nerves",
    "hair/hairs \u{2026} neck \u{2026} stand/stood/rise/rose/prickle",
    "little did \u{2026} know",
    "no matter \u{2026} took/takes/cost/costs",
    "pieces \u{2026} puzzle",
    "tapestry/symphony/kaleidoscope of",
    "cast/casting \u{2026} shadows/glow",
    "time \u{2026} tell",
    "let \u{2026} out \u{2026} breath",
    "deep/shaky/shuddering/steadying breath",
    "nod \u{2026} solemnly/grimly",
    "voice \u{2026} crack/waver/tremble/laced/tinged",
    "whirlwind/storm/swirl/cocktail/mix \u{2026} emotions",
    "haunted by",
    "share/exchange \u{2026} look/looks/glance/glances",
    "for a beat",
    "lost in \u{2026} thought/thoughts/memories",
    "voice \u{2026} drop \u{2026} to",
    "voice \u{2026} cut \u{2026} through",
    "knuckles \u{2026} whiten",
    "eyes \u{2026} widen/dart",
    "wide eyes",
    "finger/fingers \u{2026} dig \u{2026} into",
    "dancing shadows",
    "like \u{2026} physical blow",
];

#[derive(Clone, Debug, PartialEq, Eq)]
enum Step {
    Gap,
    Word(Vec<String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stale(Arc<[Vec<Step>]>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub line: usize,
    pub place: usize,
    pub sentence: String,
    pub words: String,
}

fn is_somebody(token: &str) -> bool {
    let bare = token.split(['\'', '\u{2019}']).next().unwrap_or_default();
    let mut letters = bare.chars();
    let first = letters.next().filter(|first| first.is_uppercase());
    first.is_some_and(|first| bare.len() > 1 && letters.all(|letter| letter == first))
}

fn is_gap(token: &str) -> bool {
    let is_open = token
        .chars()
        .all(|letter| matches!(letter, '.' | '*' | '\u{2026}'));
    is_open || is_somebody(token)
}

fn roots(words: &str) -> Vec<String> {
    let words = plain(words);
    words.iter().map(|word| root(word).to_owned()).collect()
}

fn steps(line: &str) -> Option<Vec<Step>> {
    let mut steps = Vec::new();
    for token in line.split_whitespace() {
        if is_gap(token) {
            if steps.last().is_some_and(|last| *last != Step::Gap) {
                steps.push(Step::Gap);
            }
        } else if token.contains('/') {
            let words: Vec<String> = token.split('/').flat_map(roots).collect();
            steps.extend((!words.is_empty()).then_some(Step::Word(words)));
        } else {
            let words = roots(token).into_iter();
            steps.extend(words.map(|word| Step::Word(vec![word])));
        }
    }
    steps.pop_if(|last| *last == Step::Gap);
    let is_long = |step: &Step| match step {
        Step::Gap => false,
        Step::Word(words) => words.iter().all(|word| word.chars().count() >= LEAST),
    };
    (steps.len() > 1 || steps.iter().any(is_long)).then_some(steps)
}

fn end_of(steps: &[Step], words: &[String], free: usize) -> Option<usize> {
    match steps {
        [] => Some(0),
        [Step::Gap, rest @ ..] => end_of(rest, words, GAP),
        [Step::Word(known), rest @ ..] => {
            let mut skips = 0..=free;
            skips.find_map(|skip| {
                let word = words.get(skip)?;
                let left = words.get(skip + 1..)?;
                let is_known = known.contains(word);
                let end = is_known.then(|| end_of(rest, left, NEAR)).flatten()?;
                Some(skip + 1 + end)
            })
        }
    }
}

fn span(steps: &[Step], words: &[String]) -> Option<(usize, usize)> {
    let mut starts = 0..words.len();
    starts.find_map(|from| Some((from, from + end_of(steps, &words[from..], 0)?)))
}

impl Default for Stale {
    fn default() -> Self {
        Self::of(&first())
    }
}

pub fn first() -> String {
    FIRST.join("\n")
}

pub fn count(list: &str) -> usize {
    list.lines().filter_map(steps).count().min(LONGEST)
}

pub fn pattern(text: &str, names: &[&str]) -> Option<String> {
    let names: Vec<String> = names.iter().flat_map(|name| plain(name)).collect();
    let words = plain(text);
    if words.len() > WORDS || text.trim().contains('\n') {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    for word in words {
        let bare = word.strip_suffix("'s").unwrap_or(&word).to_owned();
        if SMALL.contains(&bare.as_str()) || names.contains(&bare) {
            if parts.last().is_some_and(|last| last != "\u{2026}") {
                parts.push("\u{2026}".into());
            }
        } else {
            parts.push(word);
        }
    }
    parts.pop_if(|last| last == "\u{2026}");
    let line = parts.join(" ");
    steps(&line).is_some().then_some(line)
}

impl Stale {
    pub fn of(list: &str) -> Self {
        let known = list.lines().filter_map(steps).take(LONGEST);
        Self(known.collect())
    }

    pub fn none() -> Self {
        Self(Arc::default())
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn words(&self, sentence: &str) -> Option<String> {
        let own = plain(sentence);
        let roots: Vec<String> = own.iter().map(|word| root(word).to_owned()).collect();
        let spans = self.0.iter().filter_map(|steps| span(steps, &roots));
        let (from, until) = spans.min_by_key(|(from, until)| until - from)?;
        Some(own[from..until].join(" "))
    }

    fn without_common(&self, text: &[Vec<String>]) -> Self {
        let all: Vec<Vec<String>> = text.iter().flatten().map(|one| roots(one)).collect();
        let is_rare = |steps: &&Vec<Step>| {
            let many = all.iter().filter(|own| span(steps, own).is_some()).count();
            many < OFTEN || many * 4 <= all.len()
        };
        Self(self.0.iter().filter(is_rare).cloned().collect())
    }

    pub fn hits(&self, text: &str) -> Vec<Hit> {
        let lines = lines(text);
        let own = self.without_common(&lines);
        let mut hits = Vec::new();
        for (line, sentences) in lines.iter().enumerate() {
            for (place, sentence) in sentences.iter().enumerate() {
                let words = own.words(sentence);
                hits.extend(words.map(|words| Hit {
                    line,
                    place,
                    sentence: sentence.clone(),
                    words,
                }));
            }
        }
        hits.truncate(MOST);
        hits
    }

    pub fn thinned(&self, text: &str) -> String {
        let mut lines = lines(text);
        for hit in self.hits(text).into_iter().rev() {
            let line = &mut lines[hit.line];
            if line.len() > 1 && !hit.sentence.contains(MARKS) {
                line.remove(hit.place);
            }
        }
        joined(&lines)
    }
}

impl Hit {
    pub fn put(&self, text: &str, new: &str) -> String {
        let mut lines = lines(text);
        let line = lines.get_mut(self.line);
        if let Some(own) = line.and_then(|line| line.get_mut(self.place)) {
            new.clone_into(own);
        }
        joined(&lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_phrases_of_other_scenes_are_known_from_the_start() {
        let own = Stale::default();
        for text in [
            "Her eyes filled with concern.",
            "His blood turned to ice.",
            "A feeling of calm washed over him.",
            "The way back would be fraught with danger.",
            "He sets his jaw. His jaw was set.",
            "The waves threatened to swallow them.",
            "They leave no stone unturned.",
            "He felt the weight of their secrets.",
            "Her eyes reflected the glow of the lantern.",
            "They exchange a glance.",
            "Her voice drops to a whisper.",
            "She holds the edge, knuckles whitening.",
            "Tobin watches with wide eyes.",
        ] {
            assert!(own.words(text).is_some(), "{text}");
        }
        for text in [
            "She fills the jug with water and sets it on the stove.",
            "The mirror has a crack.",
            "He washes the pan and hangs it over the sink.",
            "The stone is heavy, and he weighs it in both hands.",
            "She reads the letter a second time and folds it.",
            "He tells her the time.",
            "He digs a hole with his hands.",
            "The river is wide here.",
            "The ice on the lake is thick.",
            "He pays the cost of the ferry for both of them.",
        ] {
            assert!(own.words(text).is_none(), "{text}: {:?}", own.words(text));
        }
    }

    #[test]
    fn a_phrase_is_found_in_all_its_forms() {
        let own = Stale::of("XX fingers traces YY's spine\nbreath \u{2026} hitch");
        for text in [
            "His fingers traced her spine.",
            "Her finger slowly traces the long curve of his spine.",
            "\"Wait,\" she says, and her breath hitches.",
            "Mara's breath, for a moment, hitched.",
        ] {
            assert!(own.words(text).is_some(), "{text}");
        }
        for text in [
            "He traces the river on the map with a finger.",
            "Her fingers are cold. The spine of the book is broken.",
            "She holds her breath.",
        ] {
            assert!(own.hits(text).is_empty(), "{text}");
        }
    }

    #[test]
    fn every_line_of_the_first_list_can_be_read() {
        assert_eq!(count(&first()), FIRST.len());
        let own = Stale::default();
        for text in [
            "A shiver ran down her spine.",
            "His voice was barely above a whisper.",
            "She let out a breath she didn't know she was holding.",
            "He couldn't help but smile.",
            "Her heart pounded in her chest.",
            "The air was thick with tension.",
            "Their eyes sparkled with mischief.",
            "He tucked a loose strand of hair behind her ear.",
            "She bit her lower lip.",
            "Dust motes danced in the lamplight.",
            "The question hangs heavily between them.",
            "Her heart is hammering.",
            "Her voice is steady despite the cold.",
            "His voice was carefully neutral.",
            "Her expression is unreadable.",
            "Mara's eyes narrow.",
            "His jaw tightens.",
            "The lie comes too easily.",
            "A flicker of something crosses his face.",
        ] {
            assert!(own.words(text).is_some(), "{text}");
        }
        for text in [
            "He puts the kettle on and looks for the blue cups.",
            "\"You snore,\" she says. \"Like a boat with a leak.\"",
            "The rain has found the hole in the roof again.",
            "She counts the coins twice and leaves one of them on the table.",
            "He falls down the stairs with the tray in his hands.",
        ] {
            assert_eq!(own.words(text), None, "{text}");
        }
    }

    #[test]
    fn a_careless_line_does_not_empty_a_text() {
        let own = Stale::of("\n  \nthe\nXX\n\u{2026}\nwith\nlamp light");
        let text = "A man with a hat. A dog with a bone. A cat with a bell. A cow with a name.";
        assert!(own.hits(text).is_empty());
        assert_eq!(count("\n the \nXX\n\u{2026} \u{2026}\nlamp light"), 1);
        assert!(
            Stale::none()
                .hits("A shiver ran down her spine.")
                .is_empty()
        );
    }

    #[test]
    fn a_marked_text_becomes_a_line_of_the_list() {
        let names = ["Lena", "Rook"];
        let line = pattern("Rook's fingers traced her spine", &names).unwrap();
        assert_eq!(line, "fingers traced \u{2026} spine");
        assert!(
            Stale::of(&line)
                .words("Her finger traces his spine.")
                .is_some()
        );
        assert_eq!(pattern("she", &names), None);
        assert_eq!(pattern(&"word ".repeat(20), &names), None);
    }

    #[test]
    fn a_sentence_is_changed_or_left_out_where_it_stands() {
        let own = Stale::of("breath hitched");
        let text = "He waits. Her breath hitched.\n\n\"No,\" she says, and her breath hitched.";
        let hits = own.hits(text);
        assert_eq!(hits.len(), 2);
        assert_eq!((hits[0].line, hits[0].place), (0, 1));
        assert_eq!(hits[0].words, "breath hitched");
        let new = hits[0].put(text, "She laughs.");
        assert!(new.starts_with("He waits. She laughs.\n\n\"No,\""));
        let left = own.thinned(text);
        assert_eq!(
            left,
            "He waits.\n\n\"No,\" she says, and her breath hitched."
        );
    }
}
