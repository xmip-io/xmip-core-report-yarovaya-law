use report::fixture::{Composed, LOCATIONS, held_to_its_words};
use report::{Regulations, Tally};

use crate::YarovayaLaw;

#[test]
fn it_names_each_requirement_once_cites_it_and_judges_nothing() {
    held_to_its_words(
        &Regulations::default()
            .with(Box::new(YarovayaLaw))
            .expect("held"),
    );
}

#[test]
fn it_probes_the_four_exposures_and_the_wire_each_cited_by_its_federal_law() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&YarovayaLaw);
    assert!(probed.title().contains("374-FZ"), "{}", probed.title());
    assert!(
        probed
            .rows()
            .all(|row| row.citation.contains("-FZ, Article"))
    );
    let keys = probed.requirement("Who holds the keys").expect("asked");
    assert_eq!(keys.citation, "149-FZ, Article 10.1(4.1)");
    assert_eq!(
        probed.tally(),
        Tally {
            evidence: 3,
            gap: 2,
            not_applicable: 0
        }
    );
}
