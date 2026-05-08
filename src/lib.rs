use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgeBand {
    Infant,
    Child,
    Teen,
    Adult,
    OlderAdult,
}

impl Default for AgeBand {
    fn default() -> Self {
        Self::Adult
    }
}

impl fmt::Display for AgeBand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Infant => "infant",
            Self::Child => "child",
            Self::Teen => "teen",
            Self::Adult => "adult",
            Self::OlderAdult => "older adult",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonProfile {
    pub nickname: String,
    pub age_band: AgeBand,
    pub contact_lens_user: bool,
    pub eye_makeup_user: bool,
    pub recurrent_bumps: bool,
    pub blepharitis_or_rosacea_context: bool,
    pub immune_context: bool,
    pub clinician_instruction: Option<String>,
}

impl Default for PersonProfile {
    fn default() -> Self {
        Self {
            nickname: "demo person".into(),
            age_band: AgeBand::Adult,
            contact_lens_user: false,
            eye_makeup_user: false,
            recurrent_bumps: false,
            blepharitis_or_rosacea_context: false,
            immune_context: false,
            clinician_instruction: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EyeSide {
    Left,
    Right,
    Both,
    Unknown,
}

impl Default for EyeSide {
    fn default() -> Self {
        Self::Unknown
    }
}

impl fmt::Display for EyeSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Left => "left eye",
            Self::Right => "right eye",
            Self::Both => "both eyes",
            Self::Unknown => "eye not specified",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LidSide {
    Upper,
    Lower,
    Both,
    Unknown,
}

impl Default for LidSide {
    fn default() -> Self {
        Self::Unknown
    }
}

impl fmt::Display for LidSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Upper => "upper lid",
            Self::Lower => "lower lid",
            Self::Both => "upper and lower lids",
            Self::Unknown => "lid not specified",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocationZone {
    LashEdge,
    InsideLid,
    AwayFromEdge,
    DiffuseSwelling,
    Unclear,
}

impl Default for LocationZone {
    fn default() -> Self {
        Self::Unclear
    }
}

impl fmt::Display for LocationZone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::LashEdge => "lash-edge / eyelid-margin bump",
            Self::InsideLid => "inside-lid tender bump",
            Self::AwayFromEdge => "firm lump away from lash edge",
            Self::DiffuseSwelling => "diffuse eyelid swelling",
            Self::Unclear => "unclear location",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OnsetSpeed {
    SuddenHours,
    OverDays,
    SlowWeeks,
    Unknown,
}

impl Default for OnsetSpeed {
    fn default() -> Self {
        Self::Unknown
    }
}

impl fmt::Display for OnsetSpeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::SuddenHours => "sudden / hours",
            Self::OverDays => "over days",
            Self::SlowWeeks => "slow / weeks",
            Self::Unknown => "unknown onset",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Firmness {
    Soft,
    Firm,
    Unknown,
}

impl Default for Firmness {
    fn default() -> Self {
        Self::Unknown
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scenario {
    Stye,
    Chalazion,
    Urgent,
    Recurrent,
    Uncertain,
}

impl std::str::FromStr for Scenario {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "stye" | "hordeolum" => Ok(Self::Stye),
            "chalazion" | "slow" => Ok(Self::Chalazion),
            "urgent" | "redflag" | "red-flag" => Ok(Self::Urgent),
            "recurrent" | "blepharitis" => Ok(Self::Recurrent),
            "uncertain" | "unclear" => Ok(Self::Uncertain),
            other => Err(format!(
                "unknown scenario '{other}' (try stye, chalazion, urgent, recurrent, uncertain)"
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SafetyFlags {
    pub vision_change_or_loss: bool,
    pub severe_eye_pain: bool,
    pub rapidly_worsening_redness_swelling: bool,
    pub spreading_facial_or_periorbital_swelling: bool,
    pub fever_or_systemic_illness: bool,
    pub trauma: bool,
    pub chemical_exposure: bool,
    pub painful_contact_lens_red_eye: bool,
    pub severe_headache_or_photophobia: bool,
    pub unable_to_open_eye_normally: bool,
    pub immune_compromise_with_infection_signs: bool,
}

impl SafetyFlags {
    pub fn present_reasons(&self) -> Vec<&'static str> {
        let mut reasons = Vec::new();
        if self.vision_change_or_loss {
            reasons.push("vision change or loss");
        }
        if self.severe_eye_pain {
            reasons.push("severe eye pain");
        }
        if self.rapidly_worsening_redness_swelling {
            reasons.push("rapidly worsening redness or swelling");
        }
        if self.spreading_facial_or_periorbital_swelling {
            reasons.push("spreading facial/periorbital swelling");
        }
        if self.fever_or_systemic_illness {
            reasons.push("fever or systemic illness");
        }
        if self.trauma {
            reasons.push("eye/eyelid trauma");
        }
        if self.chemical_exposure {
            reasons.push("chemical exposure");
        }
        if self.painful_contact_lens_red_eye {
            reasons.push("painful contact-lens red eye");
        }
        if self.severe_headache_or_photophobia {
            reasons.push("severe headache or light sensitivity");
        }
        if self.unable_to_open_eye_normally {
            reasons.push("unable to open eye normally");
        }
        if self.immune_compromise_with_infection_signs {
            reasons.push("immune risk with infection signs");
        }
        reasons
    }

    pub fn any(&self) -> bool {
        !self.present_reasons().is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BumpFinding {
    pub pain_score: u8,
    pub tenderness: bool,
    pub redness_score: u8,
    pub swelling_score: u8,
    pub firmness: Firmness,
    pub discharge_or_crusting: bool,
    pub watery_eye: bool,
    pub scratchy_feeling: bool,
    pub vision_change: bool,
    pub persistent_weeks: u8,
}

impl Default for BumpFinding {
    fn default() -> Self {
        Self {
            pain_score: 0,
            tenderness: false,
            redness_score: 0,
            swelling_score: 0,
            firmness: Firmness::Unknown,
            discharge_or_crusting: false,
            watery_eye: false,
            scratchy_feeling: false,
            vision_change: false,
            persistent_weeks: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HygieneContext {
    pub contacts_worn: bool,
    pub makeup_worn: bool,
    pub shared_items: bool,
    pub recent_eye_product_change: bool,
    pub rubbing: bool,
    pub attempted_squeeze_or_lance: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompressAttempt {
    pub duration_minutes: u8,
    pub frequency_per_day: u8,
    pub heat_source: String,
    pub clean_cloth: bool,
    pub too_hot_warning: bool,
    pub perceived_effect: Option<String>,
    pub stopped_due_to_worse: bool,
}

impl Default for CompressAttempt {
    fn default() -> Self {
        Self {
            duration_minutes: 10,
            frequency_per_day: 4,
            heat_source: "warm tap water".into(),
            clean_cloth: true,
            too_hot_warning: false,
            perceived_effect: None,
            stopped_due_to_worse: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EyelidEpisode {
    pub profile: PersonProfile,
    pub eye_side: EyeSide,
    pub lid_side: LidSide,
    pub location_zone: LocationZone,
    pub onset_speed: OnsetSpeed,
    pub recurrence_index: u8,
    pub finding: BumpFinding,
    pub safety: SafetyFlags,
    pub hygiene: HygieneContext,
    pub compress_attempts: Vec<CompressAttempt>,
}

impl EyelidEpisode {
    pub fn scenario(s: Scenario) -> Self {
        match s {
            Scenario::Stye => Self::stye_demo(),
            Scenario::Chalazion => Self::chalazion_demo(),
            Scenario::Urgent => Self::urgent_demo(),
            Scenario::Recurrent => Self::recurrent_demo(),
            Scenario::Uncertain => Self::uncertain_demo(),
        }
    }

    pub fn stye_demo() -> Self {
        Self {
            profile: PersonProfile {
                nickname: "Demo stye episode".into(),
                contact_lens_user: true,
                eye_makeup_user: true,
                ..Default::default()
            },
            eye_side: EyeSide::Right,
            lid_side: LidSide::Lower,
            location_zone: LocationZone::LashEdge,
            onset_speed: OnsetSpeed::OverDays,
            recurrence_index: 0,
            finding: BumpFinding {
                pain_score: 5,
                tenderness: true,
                redness_score: 4,
                swelling_score: 3,
                discharge_or_crusting: true,
                scratchy_feeling: true,
                ..Default::default()
            },
            safety: SafetyFlags::default(),
            hygiene: HygieneContext {
                contacts_worn: true,
                makeup_worn: true,
                rubbing: true,
                ..Default::default()
            },
            compress_attempts: vec![CompressAttempt::default()],
        }
    }

    pub fn chalazion_demo() -> Self {
        Self {
            profile: PersonProfile {
                nickname: "Demo chalazion-like episode".into(),
                ..Default::default()
            },
            eye_side: EyeSide::Left,
            lid_side: LidSide::Upper,
            location_zone: LocationZone::AwayFromEdge,
            onset_speed: OnsetSpeed::SlowWeeks,
            recurrence_index: 0,
            finding: BumpFinding {
                pain_score: 1,
                tenderness: false,
                redness_score: 1,
                swelling_score: 2,
                firmness: Firmness::Firm,
                persistent_weeks: 3,
                ..Default::default()
            },
            safety: SafetyFlags::default(),
            hygiene: HygieneContext::default(),
            compress_attempts: vec![],
        }
    }

    pub fn urgent_demo() -> Self {
        let mut e = Self::stye_demo();
        e.profile.nickname = "Demo urgent route-away".into();
        e.safety.vision_change_or_loss = true;
        e.safety.severe_eye_pain = true;
        e.safety.painful_contact_lens_red_eye = true;
        e.finding.vision_change = true;
        e
    }

    pub fn recurrent_demo() -> Self {
        let mut e = Self::stye_demo();
        e.profile.nickname = "Demo recurrent/blepharitis discussion".into();
        e.profile.recurrent_bumps = true;
        e.profile.blepharitis_or_rosacea_context = true;
        e.recurrence_index = 4;
        e.finding.discharge_or_crusting = true;
        e.hygiene.attempted_squeeze_or_lance = true;
        e
    }

    pub fn uncertain_demo() -> Self {
        Self {
            profile: PersonProfile {
                nickname: "Demo uncertain eyelid bump".into(),
                ..Default::default()
            },
            eye_side: EyeSide::Unknown,
            lid_side: LidSide::Unknown,
            location_zone: LocationZone::Unclear,
            onset_speed: OnsetSpeed::Unknown,
            recurrence_index: 0,
            finding: BumpFinding {
                persistent_weeks: 5,
                ..Default::default()
            },
            safety: SafetyFlags::default(),
            hygiene: HygieneContext::default(),
            compress_attempts: vec![],
        }
    }
}

impl Default for EyelidEpisode {
    fn default() -> Self {
        Self::stye_demo()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lane {
    UrgentRouteAway,
    PossibleStyeSupport,
    PossibleChalazionFollowUp,
    RecurrentBlepharitisDiscussion,
    UncertainLookalikeReview,
}

impl fmt::Display for Lane {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::UrgentRouteAway => "URGENT EYE-CARE ROUTE-AWAY",
            Self::PossibleStyeSupport => "Possible stye — conservative support and hygiene pause",
            Self::PossibleChalazionFollowUp => {
                "Possible chalazion — slow oil-gland blockage follow-up lane"
            }
            Self::RecurrentBlepharitisDiscussion => "Recurrent/blepharitis discussion lane",
            Self::UncertainLookalikeReview => "Uncertain/persistent lookalike review lane",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionCard {
    pub lane: Lane,
    pub confidence: u8,
    pub pattern_summary: String,
    pub safety_reasons: Vec<String>,
    pub support_steps: Vec<String>,
    pub followup_timer: String,
    pub professional_questions: Vec<String>,
    pub export: String,
}

pub fn classify_episode(ep: &EyelidEpisode) -> ActionCard {
    let safety_reasons: Vec<String> = ep
        .safety
        .present_reasons()
        .into_iter()
        .map(str::to_string)
        .collect();
    if !safety_reasons.is_empty() || ep.finding.vision_change {
        return urgent_card(ep, safety_reasons);
    }

    let stye_score = score_stye(ep);
    let chalazion_score = score_chalazion(ep);
    let unclear_persistent = matches!(ep.location_zone, LocationZone::Unclear)
        && matches!(ep.onset_speed, OnsetSpeed::Unknown)
        && ep.finding.persistent_weeks >= 4;
    let recurrent = ep.recurrence_index >= 2
        || ep.profile.recurrent_bumps
        || ep.profile.blepharitis_or_rosacea_context
        || ep.finding.discharge_or_crusting && ep.recurrence_index > 0;

    let mut card = if unclear_persistent {
        uncertain_card(ep)
    } else if recurrent && stye_score < 70 && chalazion_score < 70 {
        recurrent_card(ep, stye_score.max(chalazion_score).max(62))
    } else if stye_score >= chalazion_score && stye_score >= 55 {
        stye_card(ep, stye_score)
    } else if chalazion_score >= 55 {
        chalazion_card(ep, chalazion_score)
    } else if recurrent {
        recurrent_card(ep, 64)
    } else {
        uncertain_card(ep)
    };

    if recurrent && card.lane != Lane::RecurrentBlepharitisDiscussion {
        card.support_steps.push("Because bumps/crusting are recurrent, prepare a clinician discussion about blepharitis, rosacea context, recurrence prevention, and whether medication or drainage is ever indicated.".into());
        card.professional_questions.push(
            "Could recurrent eyelid-margin inflammation or blepharitis be contributing?".into(),
        );
    }
    if ep.hygiene.contacts_worn || ep.profile.contact_lens_user {
        card.support_steps.push("Pause contact lenses during the active bump/redness period and follow eye-care professional contact-lens instructions; painful red eye with contacts is urgent.".into());
    }
    if ep.hygiene.makeup_worn || ep.profile.eye_makeup_user {
        card.support_steps.push("Pause eye makeup; avoid sharing cosmetics/towels and consider replacing recently contaminated mascara or eye products.".into());
    }
    if ep.hygiene.attempted_squeeze_or_lance {
        card.support_steps.push("Do not squeeze, pop, lance, needle, or force-drain the eyelid bump; seek care sooner if symptoms worsened after manipulation.".into());
    }
    card.export = export_episode(ep, &card);
    card
}

pub fn score_stye(ep: &EyelidEpisode) -> u8 {
    let mut score = 20u8;
    if matches!(
        ep.location_zone,
        LocationZone::LashEdge | LocationZone::InsideLid
    ) {
        score += 25;
    }
    if ep.finding.tenderness || ep.finding.pain_score >= 3 {
        score += 20;
    }
    if ep.finding.redness_score >= 2 {
        score += 10;
    }
    if matches!(
        ep.onset_speed,
        OnsetSpeed::SuddenHours | OnsetSpeed::OverDays
    ) {
        score += 10;
    }
    if ep.finding.discharge_or_crusting {
        score += 8;
    }
    if matches!(ep.location_zone, LocationZone::AwayFromEdge) && ep.finding.pain_score <= 1 {
        score = score.saturating_sub(20);
    }
    score.min(95)
}

pub fn score_chalazion(ep: &EyelidEpisode) -> u8 {
    let mut score = 20u8;
    if matches!(
        ep.location_zone,
        LocationZone::AwayFromEdge | LocationZone::InsideLid
    ) {
        score += 20;
    }
    if matches!(ep.onset_speed, OnsetSpeed::SlowWeeks) || ep.finding.persistent_weeks >= 2 {
        score += 20;
    }
    if ep.finding.pain_score <= 2 && !ep.finding.tenderness {
        score += 15;
    }
    if matches!(ep.finding.firmness, Firmness::Firm) {
        score += 15;
    }
    if ep.finding.redness_score <= 1 {
        score += 5;
    }
    if matches!(ep.location_zone, LocationZone::LashEdge) && ep.finding.tenderness {
        score = score.saturating_sub(15);
    }
    score.min(95)
}

pub fn warm_compress_plan(ep: &EyelidEpisode) -> Vec<String> {
    if ep.safety.any() || ep.finding.vision_change {
        return vec!["Routine warm-compress-only advice is suppressed because urgent safety flags are present.".into()];
    }
    let mut steps = vec![
        "Use a clean warm moist cloth, warm-not-hot, typically 5–15 minutes per session up to 3–6 times daily if comfortable.".into(),
        "Rewarm safely with warm water; avoid overheated water and avoid microwaved wet cloths unless a clinician/device instruction explicitly covers safe heating.".into(),
        "Treat warmth as comfort/support, not a force-drain command; no squeezing, popping, lancing, needles, or aggressive massage.".into(),
        "Stop and seek care sooner if pain, redness, swelling, vision, burn risk, or general illness worsens.".into(),
    ];
    for attempt in &ep.compress_attempts {
        if !attempt.clean_cloth {
            steps.push("Prior compress log notes an unclean cloth: switch to a freshly cleaned cloth for each session.".into());
        }
        if attempt.too_hot_warning || attempt.stopped_due_to_worse {
            steps.push("Prior compress log raised heat/worsening concerns: stop heat attempts and contact a clinician for tailored advice.".into());
        }
    }
    steps
}

fn stye_card(ep: &EyelidEpisode, confidence: u8) -> ActionCard {
    let mut steps = warm_compress_plan(ep);
    steps.push("Keep hands clean and avoid rubbing the eye or eyelid margin.".into());
    ActionCard {
        lane: Lane::PossibleStyeSupport,
        confidence,
        pattern_summary: "Tender painful red bump near the lash edge/inside lid fits a stye-like support pattern, not a confirmed diagnosis.".into(),
        safety_reasons: vec![],
        support_steps: steps,
        followup_timer: "If a stye-like bump is not improving after about one week, worsens, or clinician instructions say sooner, arrange eye-care/medical follow-up.".into(),
        professional_questions: default_questions(),
        export: String::new(),
    }
}

fn chalazion_card(ep: &EyelidEpisode, confidence: u8) -> ActionCard {
    let mut steps = warm_compress_plan(ep);
    steps.push(
        "Track size and whether it affects lid opening or vision; do not attempt self-drainage."
            .into(),
    );
    ActionCard {
        lane: Lane::PossibleChalazionFollowUp,
        confidence,
        pattern_summary: "Slow firm less-painful eyelid lump fits a chalazion-like oil-gland blockage pattern, not tumor exclusion or a diagnosis.".into(),
        safety_reasons: vec![],
        support_steps: steps,
        followup_timer: "If a chalazion-like lump is not improving after several weeks, is large, recurrent, atypical, or affects vision, arrange eye-doctor review.".into(),
        professional_questions: default_questions(),
        export: String::new(),
    }
}

fn recurrent_card(ep: &EyelidEpisode, confidence: u8) -> ActionCard {
    let mut steps = warm_compress_plan(ep);
    steps.push("Bring a recurrence timeline instead of self-starting antibiotics, steroid drops, old prescriptions, or drainage attempts.".into());
    ActionCard {
        lane: Lane::RecurrentBlepharitisDiscussion,
        confidence,
        pattern_summary: "Repeated bumps, crusting, or blepharitis/rosacea context suggest a professional recurrence discussion.".into(),
        safety_reasons: vec![],
        support_steps: steps,
        followup_timer: "Book routine eye-care/primary-care follow-up for recurrence patterns; use urgent care sooner for any safety flag.".into(),
        professional_questions: default_questions(),
        export: String::new(),
    }
}

fn uncertain_card(ep: &EyelidEpisode) -> ActionCard {
    ActionCard {
        lane: Lane::UncertainLookalikeReview,
        confidence: 45,
        pattern_summary: "The observations do not clearly fit a simple tender stye-like or slow chalazion-like pattern.".into(),
        safety_reasons: vec![],
        support_steps: warm_compress_plan(ep),
        followup_timer: "Arrange clinician/eye-doctor review for persistent, atypical, enlarging, or unclear eyelid lumps; urgent route if safety flags appear.".into(),
        professional_questions: default_questions(),
        export: String::new(),
    }
}

fn urgent_card(ep: &EyelidEpisode, mut reasons: Vec<String>) -> ActionCard {
    if ep.finding.vision_change && !reasons.iter().any(|r| r.contains("vision")) {
        reasons.push("vision change reported in findings".into());
    }
    let questions = vec![
        "What urgent eye-care setting should evaluate these symptoms now?".into(),
        "Are contact lenses, trauma, chemical exposure, or infection spread involved?".into(),
        "Which medications or procedures are appropriate, if any, under clinician care?".into(),
    ];
    let mut card = ActionCard {
        lane: Lane::UrgentRouteAway,
        confidence: 99,
        pattern_summary: "Safety flags override stye/chalazion home-care patterning.".into(),
        safety_reasons: reasons,
        support_steps: vec![
            "Seek urgent eye-care / medical advice now based on local emergency options and existing clinician instructions.".into(),
            "Do not wear contact lenses, apply eye makeup, squeeze/lance the bump, or rely on routine compress-only care while urgent flags are present.".into(),
            "If chemical exposure occurred, follow poison/emergency flushing instructions immediately while seeking urgent care.".into(),
        ],
        followup_timer: "Now — do not wait for a one-week or several-week home-care timer when urgent flags are present.".into(),
        professional_questions: questions,
        export: String::new(),
    };
    card.export = export_episode(ep, &card);
    card
}

fn default_questions() -> Vec<String> {
    vec![
        "Does this look more like a stye, chalazion, blepharitis-related recurrence, or another eyelid condition?".into(),
        "When should antibiotics, steroid drops, drainage, or biopsy/persistent-lump review be considered by a clinician?".into(),
        "What contact-lens and eye-makeup rules should be followed until symptoms resolve?".into(),
        "What recurrence-prevention or lid-hygiene steps are appropriate for this person?".into(),
    ]
}

pub fn export_episode(ep: &EyelidEpisode, card: &ActionCard) -> String {
    let safety = if card.safety_reasons.is_empty() {
        "none reported".into()
    } else {
        card.safety_reasons.join(", ")
    };
    let contacts = ep.hygiene.contacts_worn || ep.profile.contact_lens_user;
    let makeup = ep.hygiene.makeup_worn || ep.profile.eye_makeup_user;
    let compress = if ep.compress_attempts.is_empty() {
        "no compress attempts logged".to_string()
    } else {
        ep.compress_attempts
            .iter()
            .enumerate()
            .map(|(i, c)| {
                format!(
                    "#{}: {} min, {}x/day, source={}, clean={}, too_hot={}, stopped_worse={}",
                    i + 1,
                    c.duration_minutes,
                    c.frequency_per_day,
                    c.heat_source,
                    c.clean_cloth,
                    c.too_hot_warning,
                    c.stopped_due_to_worse
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    };
    format!(
        "PALPEBRA CLINICIAN-READY EPISODE EXPORT\n\
         Person: {} ({})\n\
         Eye/lid/location: {}, {}, {}\n\
         Onset/course: {}; recurrence index: {}; persistent weeks: {}\n\
         Pain/tenderness/redness/swelling/firmness: pain {}/10, tender={}, redness {}/10, swelling {}/10, {:?}\n\
         Drainage/crusting/watery/scratchy/vision: crusting={}, watery={}, scratchy={}, vision_change={}\n\
         Hygiene context: contacts={}, makeup={}, shared_items={}, rubbing={}, attempted_squeeze_or_lance={}\n\
         Compress log: {}\n\
         Red flags: {}\n\
         Current Palpebra lane: {} (confidence {}%)\n\
         Follow-up timer: {}\n\
         Professional questions: {}\n\
         Boundary note: Palpebra is conservative education only, not diagnosis, photo interpretation, medication prescribing, or self-drainage guidance.",
        ep.profile.nickname,
        ep.profile.age_band,
        ep.eye_side,
        ep.lid_side,
        ep.location_zone,
        ep.onset_speed,
        ep.recurrence_index,
        ep.finding.persistent_weeks,
        ep.finding.pain_score,
        ep.finding.tenderness,
        ep.finding.redness_score,
        ep.finding.swelling_score,
        ep.finding.firmness,
        ep.finding.discharge_or_crusting,
        ep.finding.watery_eye,
        ep.finding.scratchy_feeling,
        ep.finding.vision_change,
        contacts,
        makeup,
        ep.hygiene.shared_items,
        ep.hygiene.rubbing,
        ep.hygiene.attempted_squeeze_or_lance,
        compress,
        safety,
        card.lane,
        card.confidence,
        card.followup_timer,
        card.professional_questions.join(" | "),
    )
}

pub fn render_report(ep: &EyelidEpisode) -> String {
    let card = classify_episode(ep);
    let mut out = String::new();
    out.push_str("Palpebra — Eyelid-Bump Care Boundary Report\n");
    out.push_str("================================================\n\n");
    out.push_str("Safety disclaimer: Palpebra is not a diagnosis engine and does not replace optometry, ophthalmology, urgent care, or clinician instructions. It never recommends squeezing, lancing, piercing, expired drops, or self-prescribed antibiotics/steroids.\n\n");
    out.push_str(&format!("Lane: {}\n", card.lane));
    out.push_str(&format!("Confidence: {}%\n", card.confidence));
    out.push_str(&format!("Pattern: {}\n", card.pattern_summary));
    if !card.safety_reasons.is_empty() {
        out.push_str(&format!(
            "Urgent reasons: {}\n",
            card.safety_reasons.join(", ")
        ));
    }
    out.push_str("\nSupport / boundary steps:\n");
    for step in &card.support_steps {
        out.push_str(&format!("- {step}\n"));
    }
    out.push_str(&format!("\nFollow-up timing: {}\n", card.followup_timer));
    out.push_str("\nClinician questions:\n");
    for q in &card.professional_questions {
        out.push_str(&format!("- {q}\n"));
    }
    out.push('\n');
    out.push_str(&card.export);
    out.push('\n');
    out
}

pub fn parse_episode_json(input: &str) -> Result<EyelidEpisode, serde_json::Error> {
    serde_json::from_str(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urgent_flags_short_circuit_home_care() {
        let ep = EyelidEpisode::urgent_demo();
        let card = classify_episode(&ep);
        assert_eq!(card.lane, Lane::UrgentRouteAway);
        assert!(card
            .support_steps
            .iter()
            .any(|s| s.contains("compress-only")));
        assert!(card.safety_reasons.iter().any(|s| s.contains("vision")));
    }

    #[test]
    fn stye_pattern_scores_and_classifies() {
        let ep = EyelidEpisode::stye_demo();
        assert!(score_stye(&ep) > score_chalazion(&ep));
        let card = classify_episode(&ep);
        assert_eq!(card.lane, Lane::PossibleStyeSupport);
        assert!(card.pattern_summary.contains("stye-like"));
    }

    #[test]
    fn chalazion_pattern_scores_and_classifies() {
        let ep = EyelidEpisode::chalazion_demo();
        assert!(score_chalazion(&ep) > score_stye(&ep));
        let card = classify_episode(&ep);
        assert_eq!(card.lane, Lane::PossibleChalazionFollowUp);
        assert!(card.followup_timer.contains("several weeks"));
    }

    #[test]
    fn warm_compress_has_heat_and_no_force_boundaries() {
        let steps = warm_compress_plan(&EyelidEpisode::stye_demo()).join("\n");
        assert!(steps.contains("warm-not-hot"));
        assert!(steps.contains("microwaved wet cloths"));
        assert!(steps.contains("no squeezing"));
    }

    #[test]
    fn urgent_suppresses_routine_compress_plan() {
        let steps = warm_compress_plan(&EyelidEpisode::urgent_demo()).join(" ");
        assert!(steps.contains("suppressed"));
    }

    #[test]
    fn contact_and_makeup_pause_added() {
        let card = classify_episode(&EyelidEpisode::stye_demo());
        let text = card.support_steps.join(" ");
        assert!(text.contains("Pause contact lenses"));
        assert!(text.contains("Pause eye makeup"));
    }

    #[test]
    fn recurrence_prompts_blepharitis_discussion() {
        let card = classify_episode(&EyelidEpisode::recurrent_demo());
        let text = format!("{} {:?}", card.pattern_summary, card.professional_questions);
        assert!(text.contains("blepharitis") || text.contains("recurrent"));
    }

    #[test]
    fn attempted_lancing_warns_no_force() {
        let card = classify_episode(&EyelidEpisode::recurrent_demo());
        assert!(card.support_steps.iter().any(|s| s.contains("lance")));
    }

    #[test]
    fn export_contains_required_clinician_fields() {
        let ep = EyelidEpisode::stye_demo();
        let report = render_report(&ep);
        for needle in [
            "Onset/course",
            "Eye/lid/location",
            "Pain/tenderness",
            "Hygiene context",
            "Compress log",
            "Red flags",
            "Professional questions",
        ] {
            assert!(report.contains(needle), "missing {needle}");
        }
    }

    #[test]
    fn uncertain_persistent_lump_routes_to_review() {
        let card = classify_episode(&EyelidEpisode::uncertain_demo());
        assert_eq!(card.lane, Lane::UncertainLookalikeReview);
        assert!(card.followup_timer.contains("persistent"));
    }

    #[test]
    fn comparator_boundary_not_lensara_haptena_or_vergenta() {
        let report = render_report(&EyelidEpisode::stye_demo()).to_lowercase();
        assert!(report.contains("eyelid-bump"));
        assert!(report.contains("stye") || report.contains("chalazion"));
        assert!(!report.contains("screen break"));
        assert!(!report.contains("allergen detective"));
        assert!(!report.contains("contact lens case replacement schedule"));
    }

    #[test]
    fn json_round_trip_episode() {
        let ep = EyelidEpisode::chalazion_demo();
        let json = serde_json::to_string(&ep).unwrap();
        let parsed = parse_episode_json(&json).unwrap();
        assert_eq!(parsed.location_zone, LocationZone::AwayFromEdge);
        assert_eq!(parsed.finding.firmness, Firmness::Firm);
    }
}
