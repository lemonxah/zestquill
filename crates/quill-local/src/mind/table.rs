use quill_files::Model;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mind {
    #[serde(rename = "nemotron-3.5-bolt:e2b")]
    Bolt,
    #[serde(rename = "gemma4:e4b")]
    GemmaE4b,
    #[default]
    #[serde(rename = "gemma4:12b")]
    Gemma12b,
    #[serde(rename = "rocinante-x:12b")]
    Rocinante,
    #[serde(rename = "mistral-nemo:12b")]
    Nemo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    Talk,
    Story,
}

pub struct Entry {
    pub key: &'static str,
    pub name: &'static str,
    pub good_for: &'static str,
    pub adult: &'static str,
    pub licence: &'static str,
    pub page: &'static str,
    pub on_card: u32,
    pub tasks: &'static [Task],
    pub config: &'static Model,
    pub layers: &'static [(&'static str, Model)],
}

macro_rules! blob {
    ($library:literal, $sum:literal, $size:literal) => {
        Model {
            address: concat!(
                "https://registry.ollama.ai/v2/library/",
                $library,
                "/blobs/sha256:",
                $sum
            ),
            file: concat!("sha256-", $sum),
            size: $size,
            sum: $sum,
        }
    };
}

static BOLT: Entry = Entry {
    key: "nemotron-3.5-bolt:e2b",
    name: "Nemotron 3.5 Bolt E2B",
    good_for: "Short talk. The smallest and quickest",
    adult: "The maker states nothing about them",
    licence: "OpenMDW 1.1, from Gemma 4 (Apache 2.0)",
    page: "https://ollama.com/library/nemotron-3.5-bolt",
    on_card: 2_000,
    tasks: &[Task::Talk],
    config: &blob!(
        "nemotron-3.5-bolt",
        "79adee5f44de61cd111392f43443bb384f37298323ebadd5a1a0cdce5f44c012",
        234
    ),
    layers: &[
        (
            "params",
            blob!(
                "nemotron-3.5-bolt",
                "454f6cdd62db1c8feee788cd023ccdbd536a945e24943e0a620d7c26dcf8fb22",
                163
            ),
        ),
        (
            "license",
            blob!(
                "nemotron-3.5-bolt",
                "bf6afc09321cbabba412015fa925ab9480d04859607f233b278334544937ea34",
                2620
            ),
        ),
        (
            "license",
            blob!(
                "nemotron-3.5-bolt",
                "18eccbec0d755c40bbd7c981e90c492f51fa5810660d94dd7cf3852ff7ecd021",
                469
            ),
        ),
        (
            "license",
            blob!(
                "nemotron-3.5-bolt",
                "600cc67cc4cb2f5ea317dcfc687ad1c74dc4bec8782bbe9db0afd83513b935b7",
                11_359
            ),
        ),
        (
            "license",
            blob!(
                "nemotron-3.5-bolt",
                "80472443a009d216e702a6e44f5d804131329359574ec4b796a91d975c646142",
                229
            ),
        ),
        (
            "model",
            blob!(
                "nemotron-3.5-bolt",
                "ca72b685d193c997f7a118aa00d95bf82b6ca69de7b91e540b4b602ac570c014",
                4_094_252_352
            ),
        ),
    ],
};

static GEMMA_E4B: Entry = Entry {
    key: "gemma4:e4b",
    name: "Gemma 4 E4B",
    good_for: "Longer talk. Knows more, answers a little later",
    adult: GOOGLE,
    licence: "Apache 2.0",
    page: "https://ollama.com/library/gemma4:e4b",
    on_card: 5_000,
    tasks: &[Task::Talk],
    config: &blob!(
        "gemma4",
        "7ca1ae564b24fefd47da34cc579b906b75024860ed4e5bfbfa6d6cbd9777cee5",
        241
    ),
    layers: &[
        (
            "model",
            blob!(
                "gemma4",
                "370c2879f17648d337b0ab4e208fdce348e24d1060064e93d7645daafd56d39c",
                5_493_439_296
            ),
        ),
        (
            "projector",
            blob!(
                "gemma4",
                "4cb21b935cd7e79daed76f3154e82f2f160ad7a9d8d22cb5f14c7b93d5fb38ba",
                991_552_256
            ),
        ),
        (
            "draft",
            blob!(
                "gemma4",
                "05612e54110f8f68bade01dfcc546cdc6914d11dde0b650a65f263f0f87bbbd2",
                98_653_280
            ),
        ),
        ("template", GEMMA_TEMPLATE),
        (
            "license",
            blob!(
                "gemma4",
                "7339fa418c9ad3e8e12e74ad0fd26a9cc4be8703f9c110728a992b193be85cb2",
                11_355
            ),
        ),
        ("params", GEMMA_PARAMS),
    ],
};

static GEMMA_12B: Entry = Entry {
    key: "gemma4:12b",
    name: "Gemma 4 12B",
    good_for: "Long talk. The largest, answers later",
    adult: GOOGLE,
    licence: "Apache 2.0",
    page: "https://ollama.com/library/gemma4:12b",
    on_card: 10_000,
    tasks: &[Task::Talk, Task::Story],
    config: &blob!(
        "gemma4",
        "e5ca99f918964e7d5a912f974eae708ae59370883a5b182fc0660fe7adf3f0e4",
        242
    ),
    layers: &[
        (
            "projector",
            blob!(
                "gemma4",
                "0cb0cd0a5c499d92942caa22fe5abb98f6e8874868d590e2b094ece4ac8e6d28",
                175_115_616
            ),
        ),
        (
            "model",
            blob!(
                "gemma4",
                "bb722270d54346adc198f213851dbe0207e87c3ecf2a0aff4d92262726215391",
                7_381_383_680
            ),
        ),
        (
            "draft",
            blob!(
                "gemma4",
                "7008a656050bed18f6741406a631e83fa75ee1a02308f2e4f40d978cfbb3ce4b",
                465_109_152
            ),
        ),
        ("template", GEMMA_TEMPLATE),
        (
            "license",
            blob!(
                "gemma4",
                "0d542e0c8804e39aa7f37eb00da5a762149dc682d7829451287e11b938e94594",
                10_174
            ),
        ),
        ("params", GEMMA_PARAMS),
    ],
};

static ROCINANTE: Entry = Entry {
    key: "rocinante-x:12b",
    name: "Rocinante-X 12B v1",
    good_for: "Stories and role play",
    adult: "Made for creative use \u{201c}which require no alignment\u{201d}; sexual content is not mentioned",
    licence: "None named by TheDrummer; from Mistral Nemo (Apache 2.0)",
    page: "https://huggingface.co/TheDrummer/Rocinante-X-12B-v1-GGUF",
    on_card: 9_200,
    tasks: &[Task::Story],
    config: &NEMO_CONFIG,
    layers: &[
        (
            "model",
            Model {
                address: "https://huggingface.co/TheDrummer/Rocinante-X-12B-v1-GGUF/resolve/249c9df0204fb7a245669f0ce5a1613eacb7a027/Rocinante-X-12B-v1b-Q4_K_M.gguf",
                file: "sha256-ab75c5bc0da7c7d447a8385af86c7499a13aac30882ec7a47e4e01d9d8730ef7",
                size: 7_477_207_328,
                sum: "ab75c5bc0da7c7d447a8385af86c7499a13aac30882ec7a47e4e01d9d8730ef7",
            },
        ),
        ("template", NEMO_TEMPLATE),
        ("license", NEMO_LICENCE),
        ("params", NEMO_PARAMS),
    ],
};

static NEMO: Entry = Entry {
    key: "mistral-nemo:12b",
    name: "Mistral Nemo 12B",
    good_for: "Stories. The model that Rocinante-X was made from",
    adult: "The maker: \u{201c}It does not have any moderation mechanisms\u{201d}",
    licence: "Apache 2.0",
    page: "https://ollama.com/library/mistral-nemo",
    on_card: 8_800,
    tasks: &[Task::Story],
    config: &NEMO_CONFIG,
    layers: &[
        (
            "model",
            blob!(
                "mistral-nemo",
                "b559938ab7a0392fc9ea9675b82280f2a15669ec3e0e0fc491c9cb0a7681cf94",
                7_071_700_672
            ),
        ),
        ("template", NEMO_TEMPLATE),
        ("license", NEMO_LICENCE),
        ("params", NEMO_PARAMS),
    ],
};

const GOOGLE: &str =
    "The maker trains and tests against \"sexually explicit content\", so it may refuse";

const GEMMA_TEMPLATE: Model = blob!(
    "gemma4",
    "b507b9c2f6ca642bffcd06665ea7c91f235fd32daeefdf875a0f938db05fb315",
    13
);
const GEMMA_PARAMS: Model = blob!(
    "gemma4",
    "2365fbb6d97bf654fdda0353b7505baa2254c662122cff0f153e4b47e6220ded",
    64
);

static NEMO_CONFIG: Model = blob!(
    "mistral-nemo",
    "65d37de20e5951c7434ad4230c51a4d5be99b8cb7407d2135074d82c40b44b45",
    486
);
const NEMO_TEMPLATE: Model = blob!(
    "mistral-nemo",
    "438402ddac7513a63010a594fbd69a11d74b7843ee686e9dc4589c01241c075a",
    683
);
const NEMO_LICENCE: Model = blob!(
    "mistral-nemo",
    "43070e2d4e532684de521b885f385d0841030efa2b1a20bafb76133a5e1379c1",
    11_356
);
const NEMO_PARAMS: Model = blob!(
    "mistral-nemo",
    "ed11eda7790d05b49395598a42b155812b17e263214292f7b87d15e14003d337",
    30
);

impl Mind {
    pub const ALL: [Self; 5] = [
        Self::Bolt,
        Self::GemmaE4b,
        Self::Gemma12b,
        Self::Rocinante,
        Self::Nemo,
    ];

    pub fn entry(self) -> &'static Entry {
        match self {
            Self::Bolt => &BOLT,
            Self::GemmaE4b => &GEMMA_E4B,
            Self::Gemma12b => &GEMMA_12B,
            Self::Rocinante => &ROCINANTE,
            Self::Nemo => &NEMO,
        }
    }

    pub fn all_for(task: Task) -> impl Iterator<Item = Self> {
        let is_fit = move |mind: &Self| mind.entry().tasks.contains(&task);
        Self::ALL.into_iter().filter(is_fit)
    }

    pub fn files(self) -> impl Iterator<Item = &'static Model> {
        let entry = self.entry();
        let layers = entry.layers.iter().map(|(_, file)| file);
        std::iter::once(entry.config).chain(layers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_is_known_by_its_key() {
        for mind in Mind::ALL {
            let key = serde_json::to_string(&mind).unwrap();
            assert_eq!(key, format!("{:?}", mind.entry().key));
            assert_eq!(serde_json::from_str::<Mind>(&key).unwrap(), mind);
        }
        assert!(Mind::all_for(Task::Talk).eq([Mind::Bolt, Mind::GemmaE4b, Mind::Gemma12b]));
        assert!(Mind::all_for(Task::Story).eq([Mind::Gemma12b, Mind::Rocinante, Mind::Nemo]));
    }

    #[test]
    fn every_file_has_a_fixed_address_and_a_sum() {
        for file in Mind::ALL.into_iter().flat_map(Mind::files) {
            assert_eq!(file.file, format!("sha256-{}", file.sum));
            assert_eq!(file.sum.len(), 64);
            assert!(file.size > 0);
            let is_named = file
                .address
                .ends_with(&format!("/blobs/sha256:{}", file.sum));
            let has_commit = file.address.split('/').any(|part| part.len() == 40);
            assert!(is_named || has_commit, "{}", file.address);
            assert!(file.address.starts_with("https://"));
        }
    }
}
