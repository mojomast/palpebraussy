use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn help_mentions_palpebra_and_scenarios() {
    let mut cmd = Command::cargo_bin("palpebra").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Stye/chalazion"))
        .stdout(predicate::str::contains("--scenario"));
}

#[test]
fn demo_prints_domain_specific_non_tty_report() {
    let mut cmd = Command::cargo_bin("palpebra").unwrap();
    cmd.arg("--demo");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains(
            "Palpebra — Eyelid-Bump Care Boundary Report",
        ))
        .stdout(predicate::str::contains("Possible stye"))
        .stdout(predicate::str::contains("no squeezing"))
        .stdout(predicate::str::contains("CLINICIAN-READY EPISODE EXPORT"));
}

#[test]
fn urgent_scenario_routes_away_in_cli() {
    let mut cmd = Command::cargo_bin("palpebra").unwrap();
    cmd.args(["--scenario", "urgent"]);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("URGENT EYE-CARE ROUTE-AWAY"))
        .stdout(predicate::str::contains("vision change"))
        .stdout(predicate::str::contains("Now — do not wait"));
}

#[test]
fn chalazion_scenario_mentions_several_weeks_and_no_self_drainage() {
    let mut cmd = Command::cargo_bin("palpebra").unwrap();
    cmd.args(["--scenario", "chalazion"]);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Possible chalazion"))
        .stdout(predicate::str::contains("several weeks"))
        .stdout(predicate::str::contains("do not attempt self-drainage"));
}

#[test]
fn json_flag_outputs_action_card_json() {
    let mut cmd = Command::cargo_bin("palpebra").unwrap();
    cmd.args(["--scenario", "recurrent", "--json"]);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\"lane\""))
        .stdout(predicate::str::contains("blepharitis"));
}
