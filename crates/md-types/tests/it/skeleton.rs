use md_types::geometry::Metres;
use md_types::thresholds::{THRESHOLDS, Thresholds};

/// WF-27: Distance and accuracy thresholds used on the device and in the record come from one shared constants table.
/// Criterion: A single constants table is read by the device and the record logic; changing a value changes both.
#[test]
fn wf_27() {
    // Device side: the arrival gate. Record side: the accuracy accept check. Both read `THRESHOLDS`.
    let device = |t: &Thresholds, acc, dist| t.arrival_gate_warns(Metres::new(acc), Metres::new(dist));
    let record = |t: &Thresholds, acc| t.accuracy_acceptable(Metres::new(acc));

    // The shipped table: 100 m accuracy (inclusive) and 250 m distance (exclusive).
    assert!(record(&THRESHOLDS, 100) && !record(&THRESHOLDS, 101));
    assert!(device(&THRESHOLDS, 100, 251) && !device(&THRESHOLDS, 100, 250));
    assert!(!device(&THRESHOLDS, 101, 1_000));

    // Change one value in the table: the device and the record logic move together.
    let tighter = Thresholds { arrival_accuracy_max: Metres::new(50), ..THRESHOLDS };
    assert!(!record(&tighter, 100) && !device(&tighter, 100, 1_000));
    assert!(record(&tighter, 50) && device(&tighter, 50, 251));

    // Change the other value.
    let farther = Thresholds { arrival_distance_min: Metres::new(500), ..THRESHOLDS };
    assert!(!device(&farther, 100, 251) && device(&farther, 100, 501));
}
