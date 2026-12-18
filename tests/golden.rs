//     open-dis-rust - Rust implementation of the IEEE 1278.1-2012 Distributed Interactive
//                     Simulation (DIS) application protocol
//     Copyright (C) 2026 MicroTeapot
//
//     Licensed under the BSD 2-Clause License

//! Golden-byte tests, as described on the Testing Strategy page of the book: PDUs
//! encoded by another DIS implementation, written out one field per line.
//!
//! The fixtures were encoded by a separate DIS codec, written from the standard's field
//! layouts independently of open-dis-rust.
//! Ten of them also go through dis-rs 0.15 unchanged; the other three differ there only in
//! fields dis-rs rebuilds from its own model of them (the DIS 6 capabilities, the spread
//! spectrum field, signal data whose length in bits is not a whole number of octets).
//!
//! Each fixture is checked both ways: the values of its builder must encode to exactly its
//! octets, and its octets must decode to those values, field by field, with every octet
//! read. The decoded PDU must then encode back to the same octets, padding included.
//! Every field holds a different, recognizable value, so a field read from the wrong place
//! shows up. The locations are synthetic points over the open ocean.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::float_cmp,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    reason = "test fixtures: exact values are expected, and a failure ends the test"
)]

use open_dis_rust::{
    Pdu,
    entity_information::{DeadReckoningParameters, EntityStatePdu},
    radio_communications::{ReceiverPdu, SignalPdu, TransmitterPdu},
    records::{
        AngularVelocityVector, ArticulatedPartVP, AttachedPartVP, BeamAntennaPattern,
        EntityAppearance, EntityCapabilities, EntityIdentifier, EntityMarking, EntityType,
        EulerAngles, EventIdentifier, ExerciseIdentifier, ModulationParameters, ModulationType,
        MunitionDescriptor, PduHeader, PduStatus, RadioType, SimulationAddress, Timestamp,
        VariableParameter, VariableTransmitterParameters, Vector, WorldCoordinates,
    },
    siso::enums::{
        AttachedPartDetachedIndicator, Country, DeadReckoningAlgorithm, DetonationResult,
        EntityKind, EntityMarkingCharacterSet, ForceId, MunitionDescriptorFuse,
        MunitionDescriptorWarhead, ProtocolVersion, ReceiverReceiverState, SignalTDLType,
        TransmitterAntennaPatternReferenceSystem, TransmitterAntennaPatternType,
        TransmitterCryptoSystem, TransmitterInputSource, TransmitterMajorModulation,
        TransmitterModulationTypeSystem, TransmitterTransmitState, VariableRecordTypes,
    },
    warfare::{DetonationPdu, FirePdu},
};

/// Parses a fixture: hex digits, with whitespace and `# comments` ignored.
fn fixture(s: &str) -> Vec<u8> {
    let digits: Vec<u8> = s
        .lines()
        .flat_map(|line| line.split('#').next().unwrap().bytes())
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    digits
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

const EXERCISE: u8 = 3;
const TIMESTAMP: u32 = 0x2A5F_0C31;
const DIS_6: ProtocolVersion = ProtocolVersion::IEEE1278_1A_1998;
const DIS_7: ProtocolVersion = ProtocolVersion::IEEE1278_1_2012;

/// Checks a fixture both ways against `expected`. `same` compares two PDUs field by field.
fn check<P: Pdu<Header = PduHeader>>(golden: &str, mut expected: P, same: fn(&P, &P)) {
    let octets = fixture(golden);

    // Encoding: the expected values give exactly the fixture's octets.
    assert_octets(
        &expected.to_bytes().unwrap(),
        &octets,
        "encoding the expected values",
    );

    // Decoding: the octets give the expected values, and all of them are read.
    let mut input = octets.as_slice();
    let mut decoded = P::deserialize(&mut input).unwrap();
    assert!(
        input.is_empty(),
        "{} octets left after decoding",
        input.len()
    );
    assert_eq!(decoded.header(), expected.header(), "header");
    same(&decoded, &expected);

    // Encoding the decoded PDU gives the same octets back.
    assert_octets(
        &decoded.to_bytes().unwrap(),
        &octets,
        "encoding the decoded PDU",
    );
}

/// Compares encoded octets with a fixture, naming the first octet that differs.
fn assert_octets(actual: &[u8], expected: &[u8], what: &str) {
    if let Some(at) = actual.iter().zip(expected).position(|(a, e)| a != e) {
        panic!(
            "{what}: octet {at} is {:#04X}, the fixture has {:#04X}",
            actual[at], expected[at]
        );
    }
    assert_eq!(actual.len(), expected.len(), "{what}: length");
}

fn header(pdu: &mut impl Pdu<Header = PduHeader>, version: ProtocolVersion, status: u8) {
    let header = pdu.header_mut();
    header.protocol_version = version;
    header.exercise_id = ExerciseIdentifier::new(EXERCISE);
    header.timestamp = Timestamp::from_raw(TIMESTAMP);
    header.pdu_status = PduStatus::from_raw(status);
}

const fn id(site: u16, application: u16, entity: u16) -> EntityIdentifier {
    EntityIdentifier::new(SimulationAddress::new(site, application), entity)
}

const fn event(site: u16, application: u16, number: u16) -> EventIdentifier {
    EventIdentifier::new(SimulationAddress::new(site, application), number)
}

const fn entity_type(
    kind: EntityKind,
    domain: u8,
    country: Country,
    [category, subcategory, specific, extra]: [u8; 4],
) -> EntityType {
    EntityType {
        kind,
        domain,
        country,
        category,
        subcategory,
        specific,
        extra,
    }
}

const fn vector(x: f32, y: f32, z: f32) -> Vector {
    Vector::new(x, y, z)
}

const fn angular_velocity(x: f32, y: f32, z: f32) -> AngularVelocityVector {
    AngularVelocityVector {
        rate_about_x_axis: x,
        rate_about_y_axis: y,
        rate_about_z_axis: z,
    }
}

const fn location(x: f64, y: f64, z: f64) -> WorldCoordinates {
    WorldCoordinates::new(x, y, z)
}

fn articulated(change: u8, attached_to: u16, parameter_type: u32, value: f32) -> VariableParameter {
    let mut part = ArticulatedPartVP::default();
    part.change_indicator = change;
    part.id_part_attached_to = attached_to;
    part.parameter_type = parameter_type;
    part.parameter_value = value;
    VariableParameter::ArticulatedPart(part)
}

const fn attached(attached_to: u16, station: u32, part: EntityType) -> VariableParameter {
    VariableParameter::AttachedPart(AttachedPartVP {
        detached_indicator: AttachedPartDetachedIndicator::Detached,
        id_part_attached_to: attached_to,
        parameter_type: station,
        attached_part_type: part,
    })
}

/// Dead reckoning other parameters holding a world orientation quaternion: parameter type 2,
/// then Qu0, Qx, Qy and Qz.
fn quaternion(qu0: u16, x: f32, y: f32, z: f32) -> [u8; 15] {
    let mut octets = [0u8; 15];
    octets[0] = 2;
    octets[1..3].copy_from_slice(&qu0.to_be_bytes());
    octets[3..7].copy_from_slice(&x.to_be_bytes());
    octets[7..11].copy_from_slice(&y.to_be_bytes());
    octets[11..15].copy_from_slice(&z.to_be_bytes());
    octets
}

const fn marking(text: &[u8; 11]) -> EntityMarking {
    EntityMarking::new(EntityMarkingCharacterSet::ASCII, *text)
}

const fn munition(
    munition_type: EntityType,
    warhead: MunitionDescriptorWarhead,
    fuse: MunitionDescriptorFuse,
    quantity: u16,
    rate: u16,
) -> MunitionDescriptor {
    MunitionDescriptor {
        munition_type,
        warhead,
        fuse,
        quantity,
        rate,
    }
}

// Field-by-field checks, for the records that have no `PartialEq`.

fn same_vector(a: &Vector, b: &Vector, what: &str) {
    assert_eq!(
        [
            a.first_vector_component,
            a.second_vector_component,
            a.third_vector_component
        ],
        [
            b.first_vector_component,
            b.second_vector_component,
            b.third_vector_component
        ],
        "{what}"
    );
}

fn same_location(a: &WorldCoordinates, b: &WorldCoordinates, what: &str) {
    assert_eq!(
        [a.x_coordinate, a.y_coordinate, a.z_coordinate],
        [b.x_coordinate, b.y_coordinate, b.z_coordinate],
        "{what}"
    );
}

fn same_angles(a: &EulerAngles, b: &EulerAngles, what: &str) {
    assert_eq!([a.psi, a.theta, a.phi], [b.psi, b.theta, b.phi], "{what}");
}

fn same_event(a: EventIdentifier, b: EventIdentifier) {
    assert_eq!(
        a.simulation_address, b.simulation_address,
        "event ID simulation address"
    );
    assert_eq!(a.event_number, b.event_number, "event number");
}

fn same_munition(a: &MunitionDescriptor, b: &MunitionDescriptor) {
    assert_eq!(a.munition_type, b.munition_type, "munition type");
    assert_eq!(a.warhead, b.warhead, "warhead");
    assert_eq!(a.fuse, b.fuse, "fuse");
    assert_eq!(a.quantity, b.quantity, "quantity");
    assert_eq!(a.rate, b.rate, "rate");
}

fn same_entity_state(a: &EntityStatePdu, b: &EntityStatePdu) {
    assert_eq!(a.entity_id, b.entity_id, "entity ID");
    assert_eq!(a.force_id, b.force_id, "force ID");
    assert_eq!(
        a.number_of_variable_parameter_records, b.number_of_variable_parameter_records,
        "number of variable parameter records"
    );
    assert_eq!(a.entity_type, b.entity_type, "entity type");
    assert_eq!(
        a.alternative_entity_type, b.alternative_entity_type,
        "alternative entity type"
    );
    same_vector(
        &a.entity_linear_velocity,
        &b.entity_linear_velocity,
        "linear velocity",
    );
    same_location(&a.entity_location, &b.entity_location, "location");
    same_angles(&a.entity_orientation, &b.entity_orientation, "orientation");
    assert_eq!(a.entity_appearance, b.entity_appearance, "appearance");
    let (da, db) = (&a.dead_reckoning_parameters, &b.dead_reckoning_parameters);
    assert_eq!(
        da.dead_reckoning_algorithm, db.dead_reckoning_algorithm,
        "dead reckoning algorithm"
    );
    assert_eq!(
        da.dead_reckoning_other_parameters, db.dead_reckoning_other_parameters,
        "dead reckoning other parameters"
    );
    same_vector(
        &da.entity_linear_acceleration,
        &db.entity_linear_acceleration,
        "acceleration",
    );
    let (va, vb) = (&da.entity_angular_velocity, &db.entity_angular_velocity);
    assert_eq!(
        [
            va.rate_about_x_axis,
            va.rate_about_y_axis,
            va.rate_about_z_axis
        ],
        [
            vb.rate_about_x_axis,
            vb.rate_about_y_axis,
            vb.rate_about_z_axis
        ],
        "angular velocity"
    );
    assert_eq!(a.entity_marking, b.entity_marking, "marking");
    assert_eq!(a.entity_capabilities, b.entity_capabilities, "capabilities");
    assert_eq!(
        a.variable_parameter_records, b.variable_parameter_records,
        "variable parameters"
    );
}

fn same_fire(a: &FirePdu, b: &FirePdu) {
    assert_eq!(a.firing_entity_id, b.firing_entity_id, "firing entity ID");
    assert_eq!(a.target_entity_id, b.target_entity_id, "target entity ID");
    assert_eq!(
        a.munition_expendable_id, b.munition_expendable_id,
        "munition ID"
    );
    same_event(a.event_id, b.event_id);
    assert_eq!(
        a.fire_mission_index, b.fire_mission_index,
        "fire mission index"
    );
    same_location(
        &a.location_in_world_coordinates,
        &b.location_in_world_coordinates,
        "location",
    );
    same_munition(&a.descriptor, &b.descriptor);
    same_vector(&a.velocity, &b.velocity, "velocity");
    assert_eq!(a.range, b.range, "range");
}

fn same_detonation(a: &DetonationPdu, b: &DetonationPdu) {
    assert_eq!(a.firing_entity_id, b.firing_entity_id, "firing entity ID");
    assert_eq!(a.target_entity_id, b.target_entity_id, "target entity ID");
    assert_eq!(
        a.exploding_entity_id, b.exploding_entity_id,
        "exploding entity ID"
    );
    same_event(a.event_id, b.event_id);
    same_vector(&a.velocity, &b.velocity, "velocity");
    same_location(
        &a.location_in_world_coordinates,
        &b.location_in_world_coordinates,
        "location",
    );
    same_munition(&a.descriptor, &b.descriptor);
    same_vector(
        &a.location_in_entitys_coordinates,
        &b.location_in_entitys_coordinates,
        "location in entity coordinates",
    );
    assert_eq!(
        a.detonation_result, b.detonation_result,
        "detonation result"
    );
    assert_eq!(
        a.number_of_variable_parameters, b.number_of_variable_parameters,
        "number of variable parameters"
    );
    assert_eq!(
        a.variable_parameters, b.variable_parameters,
        "variable parameters"
    );
}

fn same_radio_type(a: RadioType, b: RadioType) {
    assert_eq!(
        (a.entity_kind, a.domain, a.country),
        (b.entity_kind, b.domain, b.country),
        "radio type kind, domain and country"
    );
    assert_eq!(
        [a.category, a.subcategory, a.specific, a.extra],
        [b.category, b.subcategory, b.specific, b.extra],
        "radio type, last four octets"
    );
}

fn same_beam(a: &BeamAntennaPattern, b: &BeamAntennaPattern) {
    same_angles(&a.beam_direction, &b.beam_direction, "beam direction");
    assert_eq!(
        a.azimuth_beamwidth, b.azimuth_beamwidth,
        "azimuth beamwidth"
    );
    assert_eq!(
        a.elevation_beamwidth, b.elevation_beamwidth,
        "elevation beamwidth"
    );
    assert_eq!(a.reference_system, b.reference_system, "reference system");
    assert_eq!(
        [a.ez, a.ex, a.phase],
        [b.ez, b.ex, b.phase],
        "Ez, Ex and phase"
    );
}

fn same_transmitter(a: &TransmitterPdu, b: &TransmitterPdu) {
    assert_eq!(a.entity_id, b.entity_id, "entity ID");
    assert_eq!(a.radio_id, b.radio_id, "radio ID");
    same_radio_type(a.radio_type, b.radio_type);
    assert_eq!(a.transmit_state, b.transmit_state, "transmit state");
    assert_eq!(a.input_source, b.input_source, "input source");
    assert_eq!(
        a.number_of_variable_transmitter_parameters_records,
        b.number_of_variable_transmitter_parameters_records,
        "number of variable transmitter parameters records"
    );
    same_location(&a.antenna_location, &b.antenna_location, "antenna location");
    same_vector(
        &a.relative_antenna_location,
        &b.relative_antenna_location,
        "relative antenna location",
    );
    assert_eq!(
        a.antenna_pattern_type, b.antenna_pattern_type,
        "antenna pattern type"
    );
    assert_eq!(
        a.antenna_pattern_length, b.antenna_pattern_length,
        "antenna pattern length"
    );
    assert_eq!(a.frequency, b.frequency, "frequency");
    assert_eq!(
        a.transmit_frequency_bandwidth, b.transmit_frequency_bandwidth,
        "transmit frequency bandwidth"
    );
    assert_eq!(a.power, b.power, "power");
    let (ma, mb) = (&a.modulation_type, &b.modulation_type);
    assert_eq!(ma.spread_spectrum, mb.spread_spectrum, "spread spectrum");
    assert_eq!(ma.major_modulation, mb.major_modulation, "major modulation");
    assert_eq!(ma.detail, mb.detail, "modulation detail");
    assert_eq!(ma.radio_system, mb.radio_system, "radio system");
    assert_eq!(a.crypto_system, b.crypto_system, "crypto system");
    assert_eq!(a.crypto_key_id, b.crypto_key_id, "crypto key ID");
    assert_eq!(
        a.modulation_parameter_length, b.modulation_parameter_length,
        "modulation parameter length"
    );
    assert_eq!(
        a.modulation_parameters
            .as_ref()
            .map(|m| &m.record_specific_fields),
        b.modulation_parameters
            .as_ref()
            .map(|m| &m.record_specific_fields),
        "modulation parameters"
    );
    match (&a.antenna_pattern, &b.antenna_pattern) {
        (Some(pa), Some(pb)) => same_beam(pa, pb),
        (None, None) => {}
        _ => panic!("antenna pattern: present in only one of the PDUs"),
    }
    let (va, vb) = (
        &a.variable_transmitter_parameters,
        &b.variable_transmitter_parameters,
    );
    assert_eq!(
        va.len(),
        vb.len(),
        "number of variable transmitter parameters"
    );
    for (ra, rb) in va.iter().zip(vb) {
        assert_eq!(
            ra.record_type, rb.record_type,
            "variable transmitter parameter type"
        );
        assert_eq!(
            ra.record_length, rb.record_length,
            "variable transmitter parameter length"
        );
        assert_eq!(
            ra.record_specific_fields, rb.record_specific_fields,
            "variable transmitter parameter fields"
        );
    }
}

fn same_signal(a: &SignalPdu, b: &SignalPdu) {
    assert_eq!(a.entity_id, b.entity_id, "entity ID");
    assert_eq!(a.radio_id, b.radio_id, "radio ID");
    assert_eq!(a.encoding_scheme, b.encoding_scheme, "encoding scheme");
    assert_eq!(a.tdl_type, b.tdl_type, "TDL type");
    assert_eq!(a.sample_rate, b.sample_rate, "sample rate");
    assert_eq!(a.data_length, b.data_length, "data length");
    assert_eq!(a.samples, b.samples, "samples");
    assert_eq!(a.data, b.data, "data");
}

fn same_receiver(a: &ReceiverPdu, b: &ReceiverPdu) {
    assert_eq!(a.entity_id, b.entity_id, "entity ID");
    assert_eq!(a.radio_id, b.radio_id, "radio ID");
    assert_eq!(a.receiver_state, b.receiver_state, "receiver state");
    assert_eq!(a.received_power, b.received_power, "received power");
    assert_eq!(
        a.transmitter_radio_reference_id, b.transmitter_radio_reference_id,
        "transmitter entity ID"
    );
    assert_eq!(
        a.transmitter_radio_id, b.transmitter_radio_id,
        "transmitter radio ID"
    );
}

// Entity State

/// Entity State, DIS 7.
const ENTITY_STATE_V7: &str = "
    07 03 01 01                          # version 7, exercise 3, type 1 (Entity State), family 1
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 B0 0B 00                          # length 176, PDU status 0x0B, padding
    01 02 03 04 05 06                    # entity ID 258:772:1286
    02 02                                # force ID 2, 2 variable parameters
    01 02 00 E1 06 07 08 09              # entity type: 1:2:225:6:7:8:9
    01 02 00 27 0A 0B 0C 0D              # alternative entity type: 1:2:39:10:11:12:13
    42 CB 00 00 C1 44 00 00 40 70 00 00  # linear velocity: 101.5, -12.25, 3.75
    41 4E 95 57 00 00 00 00              # location x: 4008622
    C1 49 A9 98 A0 00 00 00              # location y: -3363633.25
    41 4B C4 91 E0 00 00 00              # location z: 3639587.75
    3F 00 00 00 BE 80 00 00 3F 90 00 00  # orientation psi, theta, phi: 0.5, -0.25, 1.125
    00 A1 8C 42                          # appearance 0x00A18C42
    04                                   # dead reckoning algorithm 4
    02 7F F0                             #   other parameters: type 2, Qu0 0x7FF0
    3F 00 00 00 BE 80 00 00 3E 00 00 00  #   Qx, Qy, Qz: 0.5, -0.25, 0.125
    3F 00 00 00 3F C0 00 00 C0 20 00 00  # linear acceleration: 0.5, 1.5, -2.5
    3E 00 00 00 BD 80 00 00 3E 80 00 00  # angular velocity: 0.125, -0.0625, 0.25
    01                                   # marking character set 1
    47 4F 4C 44 45 4E 2D 45 53 30 37     # marking \"GOLDEN-ES07\"
    00 00 00 05                          # capabilities 0x00000005
    00 03 00 11                          # articulated part: type 0, change 3, attached to 17
    00 00 10 0B                          #   parameter type 4107 (0x0000100B)
    3F C0 00 00                          #   parameter value 1.5
    00 00 00 00                          #   padding
    01 01 00 22                          # attached part: type 1, detached 1, attached to 34
    00 00 03 C1                          #   parameter type (station) 961
    02 02 00 E1 01 02 03 04              #   part type: 2:2:225:1:2:3:4
";
fn entity_state_v7() -> EntityStatePdu {
    let mut pdu = EntityStatePdu::new();
    header(&mut pdu, DIS_7, 0x0B);
    pdu.entity_id = id(0x0102, 0x0304, 0x0506);
    pdu.force_id = ForceId::Opposing;
    pdu.entity_type = entity_type(
        EntityKind::Platform,
        2,
        Country::UnitedStatesofAmerica,
        [6, 7, 8, 9],
    );
    pdu.alternative_entity_type =
        entity_type(EntityKind::Platform, 2, Country::Canada, [10, 11, 12, 13]);
    pdu.entity_linear_velocity = vector(101.5, -12.25, 3.75);
    pdu.entity_location = location(4_008_622.0, -3_363_633.25, 3_639_587.75);
    pdu.entity_orientation = EulerAngles::new(0.5, -0.25, 1.125);
    pdu.entity_appearance = EntityAppearance::from_raw(0x00A1_8C42);
    pdu.dead_reckoning_parameters = DeadReckoningParameters {
        dead_reckoning_algorithm:
            DeadReckoningAlgorithm::DRMHighSpeedorManeuveringEntitywithExtrapolationofOrientation,
        dead_reckoning_other_parameters: quaternion(0x7FF0, 0.5, -0.25, 0.125),
        entity_linear_acceleration: vector(0.5, 1.5, -2.5),
        entity_angular_velocity: angular_velocity(0.125, -0.0625, 0.25),
    };
    pdu.entity_marking = marking(b"GOLDEN-ES07");
    pdu.entity_capabilities = EntityCapabilities::from_raw(0x0000_0005);
    pdu.variable_parameter_records = vec![
        articulated(3, 0x0011, 0x0000_100B, 1.5),
        attached(
            0x0022,
            961,
            entity_type(
                EntityKind::Munition,
                2,
                Country::UnitedStatesofAmerica,
                [1, 2, 3, 4],
            ),
        ),
    ];
    pdu
}

#[test]
fn entity_state_v7_matches_golden_bytes() {
    check(ENTITY_STATE_V7, entity_state_v7(), same_entity_state);
}

/// Entity State, DIS 6.
const ENTITY_STATE_V6: &str = "
    06 03 01 01                          # version 6, exercise 3, type 1 (Entity State), family 1
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 A0 00 00                          # length 160, padding (2 octets)
    0A 0B 0C 0D 0E 0F                    # entity ID 2571:3085:3599
    01 01                                # force ID 1, 1 variable parameter
    01 03 00 0D 05 06 07 08              # entity type: 1:3:13:5:6:7:8
    01 03 00 27 09 0A 0B 0C              # alternative entity type: 1:3:39:9:10:11:12
    C0 F0 00 00 41 74 00 00 3E 00 00 00  # linear velocity: -7.5, 15.25, 0.125
    C1 52 5B 68 70 00 00 00              # location x: -4812193.75
    C1 4E CE 8B 00 00 00 00              # location y: -4037910
    41 30 C9 D8 80 00 00 00              # location z: 1100248.5
    BF C0 00 00 3E C0 00 00 BF 40 00 00  # orientation psi, theta, phi: -1.5, 0.375, -0.75
    00 40 10 48                          # appearance 0x00401048
    03                                   # dead reckoning algorithm 3
    02 3F FC                             #   other parameters: type 2, Qu0 0x3FFC
    BE C0 00 00 3F 40 00 00 3D 80 00 00  #   Qx, Qy, Qz: -0.375, 0.75, 0.0625
    3E 80 00 00 BF 00 00 00 3F 40 00 00  # linear acceleration: 0.25, -0.5, 0.75
    BE 80 00 00 3F 00 00 00 BE 00 00 00  # angular velocity: -0.25, 0.5, -0.125
    01                                   # marking character set 1
    47 4F 4C 44 45 4E 2D 45 53 30 36     # marking \"GOLDEN-ES06\"
    00 00 00 03                          # capabilities 0x00000003
    00 07 00 33                          # articulated part: type 0, change 7, attached to 51
    00 00 10 0C                          #   parameter type 4108 (0x0000100C)
    BF 00 00 00                          #   parameter value -0.5
    00 00 00 00                          #   padding
";
fn entity_state_v6() -> EntityStatePdu {
    let mut pdu = EntityStatePdu::new();
    header(&mut pdu, DIS_6, 0);
    pdu.entity_id = id(0x0A0B, 0x0C0D, 0x0E0F);
    pdu.force_id = ForceId::Friendly;
    pdu.entity_type = entity_type(EntityKind::Platform, 3, Country::Australia, [5, 6, 7, 8]);
    pdu.alternative_entity_type =
        entity_type(EntityKind::Platform, 3, Country::Canada, [9, 10, 11, 12]);
    pdu.entity_linear_velocity = vector(-7.5, 15.25, 0.125);
    pdu.entity_location = location(-4_812_193.75, -4_037_910.0, 1_100_248.5);
    pdu.entity_orientation = EulerAngles::new(-1.5, 0.375, -0.75);
    pdu.entity_appearance = EntityAppearance::from_raw(0x0040_1048);
    pdu.dead_reckoning_parameters = DeadReckoningParameters {
        dead_reckoning_algorithm:
            DeadReckoningAlgorithm::DRMConstantVelocityLowAccelerationLinearMotionEntitywithExtrapolationofOrientation,
        dead_reckoning_other_parameters: quaternion(0x3FFC, -0.375, 0.75, 0.0625),
        entity_linear_acceleration: vector(0.25, -0.5, 0.75),
        entity_angular_velocity: angular_velocity(-0.25, 0.5, -0.125),
    };
    pdu.entity_marking = marking(b"GOLDEN-ES06");
    pdu.entity_capabilities = EntityCapabilities::from_raw(0x0000_0003);
    pdu.variable_parameter_records = vec![articulated(7, 0x0033, 0x0000_100C, -0.5)];
    pdu
}

#[test]
fn entity_state_v6_matches_golden_bytes() {
    check(ENTITY_STATE_V6, entity_state_v6(), same_entity_state);
}

// Fire

/// Fire, DIS 7.
const FIRE_V7: &str = "
    07 03 02 02                          # version 7, exercise 3, type 2 (Fire), family 2
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 60 02 00                          # length 96, PDU status 0x02, padding
    11 01 11 02 11 03                    # firing entity ID 4353:4354:4355
    12 01 12 02 12 03                    # target entity ID 4609:4610:4611
    13 01 13 02 13 03                    # munition ID 4865:4866:4867
    11 01 11 02 14 01                    # event ID 4353:4354:5121
    00 A0 B0 C0                          # fire mission index 10531008 (0x00A0B0C0)
    41 4E 91 7B 20 00 00 00              # location x: 4006646.25
    C1 49 AB 03 C0 00 00 00              # location y: -3364359.5
    41 4B C5 C9 00 00 00 00              # location z: 3640210
    02 08 00 E1 03 04 05 06              # munition type: 2:8:225:3:4:5:6
    05 14 04 B0                          # warhead 1300, fuse 1200
    00 07 00 78                          # quantity 7, rate 120
    43 7A 80 00 C1 24 00 00 41 F6 00 00  # velocity: 250.5, -10.25, 30.75
    45 A4 14 00                          # range 5250.5
";
fn fire_v7() -> FirePdu {
    let mut pdu = FirePdu::new();
    header(&mut pdu, DIS_7, 0x02);
    pdu.firing_entity_id = id(0x1101, 0x1102, 0x1103);
    pdu.target_entity_id = id(0x1201, 0x1202, 0x1203);
    pdu.munition_expendable_id = id(0x1301, 0x1302, 0x1303);
    pdu.event_id = event(0x1101, 0x1102, 0x1401);
    pdu.fire_mission_index = 0x00A0_B0C0;
    pdu.location_in_world_coordinates = location(4_006_646.25, -3_364_359.5, 3_640_210.0);
    pdu.descriptor = munition(
        entity_type(
            EntityKind::Munition,
            8,
            Country::UnitedStatesofAmerica,
            [3, 4, 5, 6],
        ),
        MunitionDescriptorWarhead::HEFragmentation,
        MunitionDescriptorFuse::ContactDelayed,
        7,
        120,
    );
    pdu.velocity = vector(250.5, -10.25, 30.75);
    pdu.range = 5250.5;
    pdu
}

#[test]
fn fire_v7_matches_golden_bytes() {
    check(FIRE_V7, fire_v7(), same_fire);
}

/// Fire, DIS 6.
const FIRE_V6: &str = "
    06 03 02 02                          # version 6, exercise 3, type 2 (Fire), family 2
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 60 00 00                          # length 96, padding (2 octets)
    21 01 21 02 21 03                    # firing entity ID 8449:8450:8451
    22 01 22 02 22 03                    # target entity ID 8705:8706:8707
    23 01 23 02 23 03                    # munition ID 8961:8962:8963
    21 01 21 02 24 01                    # event ID 8449:8450:9217
    00 00 0D 0E                          # fire mission index 3342 (0x00000D0E)
    C1 52 5C A5 D0 00 00 00              # location x: -4813463.25
    C1 4E CB 08 60 00 00 00              # location y: -4036112.75
    41 30 CE 1B 80 00 00 00              # location z: 1101339.5
    02 02 00 0D 04 05 06 07              # munition type: 2:2:13:4:5:6:7
    06 40 00 C8                          # warhead 1600, fuse 200
    00 03 00 3C                          # quantity 3, rate 60
    C3 9B 20 00 42 36 00 00 C1 42 00 00  # velocity: -310.25, 45.5, -12.125
    44 E1 08 00                          # range 1800.25
";
fn fire_v6() -> FirePdu {
    let mut pdu = FirePdu::new();
    header(&mut pdu, DIS_6, 0);
    pdu.firing_entity_id = id(0x2101, 0x2102, 0x2103);
    pdu.target_entity_id = id(0x2201, 0x2202, 0x2203);
    pdu.munition_expendable_id = id(0x2301, 0x2302, 0x2303);
    pdu.event_id = event(0x2101, 0x2102, 0x2401);
    pdu.fire_mission_index = 0x0000_0D0E;
    pdu.location_in_world_coordinates = location(-4_813_463.25, -4_036_112.75, 1_101_339.5);
    pdu.descriptor = munition(
        entity_type(EntityKind::Munition, 2, Country::Australia, [4, 5, 6, 7]),
        MunitionDescriptorWarhead::HEShapedCharge,
        MunitionDescriptorFuse::PointDetonation,
        3,
        60,
    );
    pdu.velocity = vector(-310.25, 45.5, -12.125);
    pdu.range = 1800.25;
    pdu
}

#[test]
fn fire_v6_matches_golden_bytes() {
    check(FIRE_V6, fire_v6(), same_fire);
}

// Detonation

/// Detonation, DIS 7.
const DETONATION_V7: &str = "
    07 03 03 02                          # version 7, exercise 3, type 3 (Detonation), family 2
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 88 02 00                          # length 136, PDU status 0x02, padding
    31 01 31 02 31 03                    # firing entity ID 12545:12546:12547
    32 01 32 02 32 03                    # target entity ID 12801:12802:12803
    33 01 33 02 33 03                    # exploding entity ID 13057:13058:13059
    31 01 31 02 34 01                    # event ID 12545:12546:13313
    C2 F1 00 00 42 05 00 00 C1 0C 00 00  # velocity: -120.5, 33.25, -8.75
    41 4E 92 0C A0 00 00 00              # location x: 4006937.25
    C1 49 A2 2E 60 00 00 00              # location y: -3359836.75
    41 4B C4 C2 20 00 00 00              # location z: 3639684.25
    02 01 00 27 02 03 04 05              # munition type: 2:1:39:2:3:4:5
    05 78 04 4C                          # warhead 1400, fuse 1100
    00 02 00 5A                          # quantity 2, rate 90
    3F A0 00 00 BF 00 00 00 40 00 00 00  # location in entity coordinates: 1.25, -0.5, 2
    01 02 00 00                          # detonation result 1, 2 variable parameters, padding
    00 09 00 44                          # articulated part: type 0, change 9, attached to 68
    00 00 10 11                          #   parameter type 4113 (0x00001011)
    3F 40 00 00                          #   parameter value 0.75
    00 00 00 00                          #   padding
    01 01 00 55                          # attached part: type 1, detached 1, attached to 85
    00 00 03 C2                          #   parameter type (station) 962
    02 02 00 0D 04 05 06 07              #   part type: 2:2:13:4:5:6:7
";
fn detonation_v7() -> DetonationPdu {
    let mut pdu = DetonationPdu::new();
    header(&mut pdu, DIS_7, 0x02);
    pdu.firing_entity_id = id(0x3101, 0x3102, 0x3103);
    pdu.target_entity_id = id(0x3201, 0x3202, 0x3203);
    pdu.exploding_entity_id = id(0x3301, 0x3302, 0x3303);
    pdu.event_id = event(0x3101, 0x3102, 0x3401);
    pdu.velocity = vector(-120.5, 33.25, -8.75);
    pdu.location_in_world_coordinates = location(4_006_937.25, -3_359_836.75, 3_639_684.25);
    pdu.descriptor = munition(
        entity_type(EntityKind::Munition, 1, Country::Canada, [2, 3, 4, 5]),
        MunitionDescriptorWarhead::HEAntiTank,
        MunitionDescriptorFuse::ContactInstant,
        2,
        90,
    );
    pdu.location_in_entitys_coordinates = vector(1.25, -0.5, 2.0);
    pdu.detonation_result = DetonationResult::EntityImpact;
    pdu.variable_parameters = vec![
        articulated(9, 0x0044, 0x0000_1011, 0.75),
        attached(
            0x0055,
            962,
            entity_type(EntityKind::Munition, 2, Country::Australia, [4, 5, 6, 7]),
        ),
    ];
    pdu
}

#[test]
fn detonation_v7_matches_golden_bytes() {
    check(DETONATION_V7, detonation_v7(), same_detonation);
}

/// Detonation, DIS 6.
const DETONATION_V6: &str = "
    06 03 03 02                          # version 6, exercise 3, type 3 (Detonation), family 2
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 78 00 00                          # length 120, padding (2 octets)
    41 01 41 02 41 03                    # firing entity ID 16641:16642:16643
    42 01 42 02 42 03                    # target entity ID 16897:16898:16899
    43 01 43 02 43 03                    # exploding entity ID 17153:17154:17155
    41 01 41 02 44 01                    # event ID 16641:16642:17409
    42 71 00 00 C2 8D 00 00 C2 BF 80 00  # velocity: 60.25, -70.5, -95.75
    C1 52 5A 6E A0 00 00 00              # location x: -4811194.5
    C1 4E CF B3 60 00 00 00              # location y: -4038502.75
    41 30 D2 5B 00 00 00 00              # location z: 1102427
    02 09 00 0D 05 06 07 08              # munition type: 2:9:13:5:6:7:8
    03 E8 04 B1                          # warhead 1000, fuse 1201
    00 04 00 1E                          # quantity 4, rate 30
    BE 80 00 00 3F 40 00 00 BF C0 00 00  # location in entity coordinates: -0.25, 0.75, -1.5
    03 01 00 00                          # detonation result 3, 1 variable parameter, padding
    00 02 00 66                          # articulated part: type 0, change 2, attached to 102
    00 00 10 14                          #   parameter type 4116 (0x00001014)
    C0 10 00 00                          #   parameter value -2.25
    00 00 00 00                          #   padding
";
fn detonation_v6() -> DetonationPdu {
    let mut pdu = DetonationPdu::new();
    header(&mut pdu, DIS_6, 0);
    pdu.firing_entity_id = id(0x4101, 0x4102, 0x4103);
    pdu.target_entity_id = id(0x4201, 0x4202, 0x4203);
    pdu.exploding_entity_id = id(0x4301, 0x4302, 0x4303);
    pdu.event_id = event(0x4101, 0x4102, 0x4401);
    pdu.velocity = vector(60.25, -70.5, -95.75);
    pdu.location_in_world_coordinates = location(-4_811_194.5, -4_038_502.75, 1_102_427.0);
    pdu.descriptor = munition(
        entity_type(EntityKind::Munition, 9, Country::Australia, [5, 6, 7, 8]),
        MunitionDescriptorWarhead::HighExplosive,
        MunitionDescriptorFuse::Delay10ms,
        4,
        30,
    );
    pdu.location_in_entitys_coordinates = vector(-0.25, 0.75, -1.5);
    pdu.detonation_result = DetonationResult::GroundImpact;
    pdu.variable_parameters = vec![articulated(2, 0x0066, 0x0000_1014, -2.25)];
    pdu
}

#[test]
fn detonation_v6_matches_golden_bytes() {
    check(DETONATION_V6, detonation_v6(), same_detonation);
}

// Transmitter

/// Transmitter, DIS 7, with modulation parameters, a beam antenna pattern and variable transmitter
/// parameter records.
const TRANSMITTER_V7: &str = "
    07 03 19 04                          # version 7, exercise 3, type 25 (Transmitter), family 4
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 B8 22 00                          # length 184, PDU status 0x22, padding
    51 01 51 02 51 03                    # entity ID 20737:20738:20739
    00 05                                # radio ID 5
    07 02 00 27 01 02 03 04              # radio type: 7:2:39:1:2:3:4
    02 03 00 02                          # transmit state 2, input source 3, 2 variable parameters
    41 4E 95 26 C0 00 00 00              # antenna location x: 4008525.5
    C1 49 AB C4 60 00 00 00              # antenna location y: -3364744.75
    41 4B C2 CC A0 00 00 00              # antenna location z: 3638681.25
    3F C0 00 00 BF 40 00 00 40 10 00 00  # relative antenna location: 1.5, -0.75, 2.25
    00 01 00 28                          # antenna pattern type 1, length 40
    00 00 00 00 0E F8 3E B0              # frequency 251150000 Hz
    46 C3 50 00                          # transmit frequency bandwidth 25000 Hz
    42 16 00 00                          # power 37.5 dBm
    00 03 00 03                          # modulation: spread spectrum 0x0003, major modulation 3
    00 02 00 05                          #   detail 2, radio system 5
    00 08 81 23                          # crypto system 8, crypto key ID 0x8123
    10 00 00 00                          # modulation parameter length 16, padding
    51 52 53 54 55 56 57 58 59 5A 5B 5C 5D 5E 5F 60  # modulation parameters
    3E 80 00 00 BE 00 00 00 3F 00 00 00  # beam antenna pattern: direction 0.25, -0.125, 0.5
    3F 40 00 00                          #   azimuth beamwidth 0.75
    3E C0 00 00                          #   elevation beamwidth 0.375
    01 00 00 00                          #   reference system 1, padding
    3D 80 00 00                          #   Ez 0.0625
    3D 00 00 00                          #   Ex 0.03125
    3F A0 00 00                          #   phase 1.25
    00 00 00 00                          #   padding
    00 00 0B B8 00 10                    # variable transmitter parameters: type 3000, length 16
    71 72 73 74 75 76 77 78 79 7A        #   record-specific fields
    00 00 85 34 00 08                    # variable transmitter parameters: type 34100, length 8
    01 2C                                #   record-specific fields
";
fn transmitter_v7() -> TransmitterPdu {
    let mut pdu = TransmitterPdu::new();
    header(&mut pdu, DIS_7, 0x22);
    pdu.entity_id = id(0x5101, 0x5102, 0x5103);
    pdu.radio_id = 5;
    pdu.radio_type = RadioType {
        entity_kind: EntityKind::Radio,
        domain: 2,
        country: Country::Canada,
        category: 1,
        subcategory: 2,
        specific: 3,
        extra: 4,
    };
    pdu.transmit_state = TransmitterTransmitState::Onandtransmitting;
    pdu.input_source = TransmitterInputSource::FirstOfficer;
    pdu.antenna_location = location(4_008_525.5, -3_364_744.75, 3_638_681.25);
    pdu.relative_antenna_location = vector(1.5, -0.75, 2.25);
    pdu.antenna_pattern_type = TransmitterAntennaPatternType::Beam;
    pdu.frequency = 251_150_000;
    pdu.transmit_frequency_bandwidth = 25_000.0;
    pdu.power = 37.5;
    pdu.modulation_type = ModulationType::new(
        0x0003,
        TransmitterMajorModulation::Angle,
        2,
        TransmitterModulationTypeSystem::SINCGARS,
    );
    pdu.crypto_system = TransmitterCryptoSystem::KY57;
    pdu.crypto_key_id = 0x8123;
    pdu.modulation_parameters = Some(ModulationParameters {
        record_specific_fields: (0x51..=0x60).collect(),
    });
    let mut beam = BeamAntennaPattern::default();
    beam.beam_direction = EulerAngles::new(0.25, -0.125, 0.5);
    beam.azimuth_beamwidth = 0.75;
    beam.elevation_beamwidth = 0.375;
    beam.reference_system = TransmitterAntennaPatternReferenceSystem::WorldCoordinates;
    beam.ez = 0.0625;
    beam.ex = 0.031_25;
    beam.phase = 1.25;
    pdu.antenna_pattern = Some(beam);
    pdu.variable_transmitter_parameters = vec![
        VariableTransmitterParameters {
            record_type: VariableRecordTypes::HighFidelityHAVEQUICKSATURNRadio,
            record_length: 16,
            record_specific_fields: (0x71..=0x7A).collect(),
        },
        VariableTransmitterParameters {
            record_type: VariableRecordTypes::Age,
            record_length: 8,
            record_specific_fields: vec![0x01, 0x2C],
        },
    ];
    pdu
}

#[test]
fn transmitter_v7_matches_golden_bytes() {
    check(TRANSMITTER_V7, transmitter_v7(), same_transmitter);
}

/// Transmitter, DIS 6: octets 30-31 are padding (zero here), with modulation parameters and no
/// antenna pattern.
const TRANSMITTER_V6: &str = "
    06 03 19 04                          # version 6, exercise 3, type 25 (Transmitter), family 4
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 70 00 00                          # length 112, padding (2 octets)
    61 01 61 02 61 03                    # entity ID 24833:24834:24835
    00 06                                # radio ID 6
    07 01 00 E1 02 05 06 07              # radio type: 7:1:225:2:5:6:7
    01 07 00 00                          # transmit state 1, input source 7, padding
    C1 52 5C 42 20 00 00 00              # antenna location x: -4813064.5
    C1 4E CD 2C A0 00 00 00              # antenna location y: -4037209.25
    41 30 C5 9B 80 00 00 00              # antenna location z: 1099163.5
    BF 00 00 00 3E 80 00 00 40 60 00 00  # relative antenna location: -0.5, 0.25, 3.5
    00 06 00 00                          # antenna pattern type 6, length 0
    00 00 00 00 01 CA 25 28              # frequency 30025000 Hz
    46 43 50 00                          # transmit frequency bandwidth 12500 Hz
    42 20 00 00                          # power 40 dBm
    00 00 00 01                          # modulation: spread spectrum 0x0000, major modulation 1
    00 01 00 01                          #   detail 1, radio system 1
    00 02 00 42                          # crypto system 2, crypto key ID 0x0042
    08 00 00 00                          # modulation parameter length 8, padding
    91 92 93 94 95 96 97 98              # modulation parameters
";
fn transmitter_v6() -> TransmitterPdu {
    let mut pdu = TransmitterPdu::new();
    header(&mut pdu, DIS_6, 0);
    pdu.entity_id = id(0x6101, 0x6102, 0x6103);
    pdu.radio_id = 6;
    pdu.radio_type = RadioType {
        entity_kind: EntityKind::Radio,
        domain: 1,
        country: Country::UnitedStatesofAmerica,
        category: 2,
        subcategory: 5,
        specific: 6,
        extra: 7,
    };
    pdu.transmit_state = TransmitterTransmitState::Onbutnottransmitting;
    pdu.input_source = TransmitterInputSource::Commander;
    pdu.antenna_location = location(-4_813_064.5, -4_037_209.25, 1_099_163.5);
    pdu.relative_antenna_location = vector(-0.5, 0.25, 3.5);
    pdu.antenna_pattern_type = TransmitterAntennaPatternType::Omnidirectional;
    pdu.frequency = 30_025_000;
    pdu.transmit_frequency_bandwidth = 12_500.0;
    pdu.power = 40.0;
    pdu.modulation_type = ModulationType::new(
        0,
        TransmitterMajorModulation::Amplitude,
        1,
        TransmitterModulationTypeSystem::GenericRadioorSimpleIntercom,
    );
    pdu.crypto_system = TransmitterCryptoSystem::KY58;
    pdu.crypto_key_id = 0x0042;
    pdu.modulation_parameters = Some(ModulationParameters {
        record_specific_fields: (0x91..=0x98).collect(),
    });
    pdu
}

#[test]
fn transmitter_v6_matches_golden_bytes() {
    check(TRANSMITTER_V6, transmitter_v6(), same_transmitter);
}

// Signal

/// Signal, DIS 7, raw binary: 44 bits of data, so the data is padded to 32 bits.
const SIGNAL_V7_RAW_BINARY: &str = "
    07 03 1A 04                          # version 7, exercise 3, type 26 (Signal), family 4
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 28 22 00                          # length 40, PDU status 0x22, padding
    71 01 71 02 71 03                    # entity ID 28929:28930:28931
    00 09                                # radio ID 9
    40 03 00 06                          # encoding scheme 0x4003, TDL type 6
    00 00 25 80                          # sample rate 9600
    00 2C 00 03                          # data length 44 bits, 3 samples
    A1 B2 C3 D4 E5 F0                    # data, 6 octets
    00 00                                # padding to 32 bits
";
fn signal_v7_raw_binary() -> SignalPdu {
    let mut pdu = SignalPdu::new();
    header(&mut pdu, DIS_7, 0x22);
    pdu.entity_id = id(0x7101, 0x7102, 0x7103);
    pdu.radio_id = 9;
    pdu.encoding_scheme = 0x4003;
    pdu.tdl_type = SignalTDLType::Link16LegacyFormatJTIDSTADILJ;
    pdu.sample_rate = 9600;
    pdu.data_length = 44;
    pdu.samples = 3;
    pdu.data = vec![0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF0];
    pdu
}

#[test]
fn signal_v7_raw_binary_matches_golden_bytes() {
    check(SIGNAL_V7_RAW_BINARY, signal_v7_raw_binary(), same_signal);
}

/// Signal, DIS 7, encoded audio: eight 16-bit linear PCM samples.
const SIGNAL_V7_ENCODED_AUDIO: &str = "
    07 03 1A 04                          # version 7, exercise 3, type 26 (Signal), family 4
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 30 12 00                          # length 48, PDU status 0x12, padding
    75 01 75 02 75 03                    # entity ID 29953:29954:29955
    00 0A                                # radio ID 10
    00 04 00 00                          # encoding scheme 0x0004, TDL type 0
    00 00 1F 40                          # sample rate 8000
    00 80 00 08                          # data length 128 bits, 8 samples
    01 02 FE FD 12 34 ED CB 7F FF 80 01 0F 0F F0 F0  # data, 16 octets
";
fn signal_v7_encoded_audio() -> SignalPdu {
    let mut pdu = SignalPdu::new();
    header(&mut pdu, DIS_7, 0x12);
    pdu.entity_id = id(0x7501, 0x7502, 0x7503);
    pdu.radio_id = 10;
    pdu.encoding_scheme = 0x0004;
    pdu.tdl_type = SignalTDLType::Other;
    pdu.sample_rate = 8000;
    pdu.data_length = 128;
    pdu.samples = 8;
    pdu.data = [
        0x0102_u16, 0xFEFD, 0x1234, 0xEDCB, 0x7FFF, 0x8001, 0x0F0F, 0xF0F0,
    ]
    .iter()
    .flat_map(|sample| sample.to_be_bytes())
    .collect();
    pdu
}

#[test]
fn signal_v7_encoded_audio_matches_golden_bytes() {
    check(
        SIGNAL_V7_ENCODED_AUDIO,
        signal_v7_encoded_audio(),
        same_signal,
    );
}

/// Signal, DIS 6, encoded audio: nine 8-bit mu-law samples, padded to 32 bits.
const SIGNAL_V6: &str = "
    06 03 1A 04                          # version 6, exercise 3, type 26 (Signal), family 4
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 2C 00 00                          # length 44, padding (2 octets)
    81 01 81 02 81 03                    # entity ID 33025:33026:33027
    00 0C                                # radio ID 12
    00 01 00 00                          # encoding scheme 0x0001, TDL type 0
    00 00 3E 80                          # sample rate 16000
    00 48 00 09                          # data length 72 bits, 9 samples
    11 22 33 44 55 66 77 88 99           # data, 9 octets
    00 00 00                             # padding to 32 bits
";
fn signal_v6() -> SignalPdu {
    let mut pdu = SignalPdu::new();
    header(&mut pdu, DIS_6, 0);
    pdu.entity_id = id(0x8101, 0x8102, 0x8103);
    pdu.radio_id = 12;
    pdu.encoding_scheme = 0x0001;
    pdu.tdl_type = SignalTDLType::Other;
    pdu.sample_rate = 16_000;
    pdu.data_length = 72;
    pdu.samples = 9;
    pdu.data = vec![0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99];
    pdu
}

#[test]
fn signal_v6_matches_golden_bytes() {
    check(SIGNAL_V6, signal_v6(), same_signal);
}

// Receiver

/// Receiver, DIS 7.
const RECEIVER_V7: &str = "
    07 03 1B 04                          # version 7, exercise 3, type 27 (Receiver), family 4
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 24 22 00                          # length 36, PDU status 0x22, padding
    91 01 91 02 91 03                    # entity ID 37121:37122:37123
    00 0B                                # radio ID 11
    00 02 00 00                          # receiver state 2, padding
    C2 AF 00 00                          # received power -87.5 dBm
    51 01 51 02 51 03                    # transmitter entity ID 20737:20738:20739
    00 05                                # transmitter radio ID 5
";
fn receiver_v7() -> ReceiverPdu {
    let mut pdu = ReceiverPdu::new();
    header(&mut pdu, DIS_7, 0x22);
    pdu.entity_id = id(0x9101, 0x9102, 0x9103);
    pdu.radio_id = 11;
    pdu.receiver_state = ReceiverReceiverState::Onandreceiving;
    pdu.received_power = -87.5;
    pdu.transmitter_radio_reference_id = id(0x5101, 0x5102, 0x5103);
    pdu.transmitter_radio_id = 5;
    pdu
}

#[test]
fn receiver_v7_matches_golden_bytes() {
    check(RECEIVER_V7, receiver_v7(), same_receiver);
}

/// Receiver, DIS 6.
const RECEIVER_V6: &str = "
    06 03 1B 04                          # version 6, exercise 3, type 27 (Receiver), family 4
    2A 5F 0C 31                          # timestamp 0x2A5F0C31
    00 24 00 00                          # length 36, padding (2 octets)
    A1 01 A1 02 A1 03                    # entity ID 41217:41218:41219
    00 0D                                # radio ID 13
    00 01 00 00                          # receiver state 1, padding
    C2 CA 80 00                          # received power -101.25 dBm
    61 01 61 02 61 03                    # transmitter entity ID 24833:24834:24835
    00 06                                # transmitter radio ID 6
";
fn receiver_v6() -> ReceiverPdu {
    let mut pdu = ReceiverPdu::new();
    header(&mut pdu, DIS_6, 0);
    pdu.entity_id = id(0xA101, 0xA102, 0xA103);
    pdu.radio_id = 13;
    pdu.receiver_state = ReceiverReceiverState::Onbutnotreceiving;
    pdu.received_power = -101.25;
    pdu.transmitter_radio_reference_id = id(0x6101, 0x6102, 0x6103);
    pdu.transmitter_radio_id = 6;
    pdu
}

#[test]
fn receiver_v6_matches_golden_bytes() {
    check(RECEIVER_V6, receiver_v6(), same_receiver);
}
