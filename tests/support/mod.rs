//     open-dis-rust - Rust implementation of the IEEE 1278.1-2012 Distributed Interactive
//                     Simulation (DIS) application protocol
//     Copyright (C) 2026 MicroTeapot
//
//     Licensed under the BSD 2-Clause License

//! Valid encodings of every PDU type, the starting points of the malformed input
//! tests, and the helpers that change them.

// Each test executable uses part of this module.
#![allow(dead_code)]

use open_dis_rust::{
    distributed_emissions::{
        AcousticBeamData, AcousticEmitterSystemData, ApaData, DesignatorPdu,
        ElectromagneticEmissionBeamData, ElectromagneticEmissionSystemData,
        ElectromagneticEmissionsPdu, IFFPdu, IffLayer2, ShaftRPMs, SupplementalEmissionPdu,
        UnderwaterAcousticPdu,
    },
    entity_information::{
        AttributePdu, AttributeRecordSet, CollisionElasticPdu, CollisionPdu, EntityStatePdu,
        EntityStateUpdatePdu,
    },
    entity_management::{
        AggregateStatePdu, IsGroupOfPdu, IsPartOfPdu, SilentAggregateSystem, TransferOwnershipPdu,
    },
    information_operations::{InformationOperationsActionPdu, InformationOperationsReportPdu},
    live_entity_information::{
        AppearancePdu, ArticulatedPartsPdu, LiveEntityDetonationPdu, LiveEntityFirePdu,
        TimeSpacePositionInformationPdu,
    },
    logistics::{
        RepairCompletePdu, RepairResponsePdu, ResupplyCancelPdu, ResupplyOfferPdu,
        ResupplyReceivedPdu, ServiceRequestPdu,
    },
    minefield::{
        Mine, MinefieldDataPdu, MinefieldQueryPdu, MinefieldResponseNackPdu, MinefieldStatePdu,
        Point,
    },
    prelude::*,
    radio_communications::{
        IntercomControlPdu, IntercomSignalPdu, ReceiverPdu, SignalPdu, TransmitterPdu,
    },
    records::{
        AggregateIdentifier, Attribute, BeamAntennaPattern, DataRepresentationType, Environment,
        EulerAngles, FixedDatumRecord, GridAxisDescriptor, GridAxisType, GridData,
        IFFFundamentalParameterData, IntercomCommunicationsParameters, LinearSegmentParameter,
        ModulationParameters, PropulsionSystemData, RecordSpecification,
        RecordSpecificationElement, SilentEntitySystem, StandardVariableRecord,
        StandardVariableSpecification, SupplyQuantity, TrackJamData, VariableDatumRecord,
        VariableParameter, VariableTransmitterParameters, Vector, VectoringNozzleSystemData,
        WorldCoordinates,
    },
    simulation_management::{
        AcknowledgePdu, ActionRequestPdu, ActionResponsePdu, CommentPdu, CreateEntityPdu, DataPdu,
        DataQueryPdu, EventReportPdu, RemoveEntityPdu, SetDataPdu, StartResumePdu, StopFreezePdu,
    },
    simulation_management_with_reliability::{
        AcknowledgeReliablePdu, ActionRequestReliablePdu, ActionResponseReliablePdu,
        CommentReliablePdu, CreateEntityReliablePdu, DataQueryReliablePdu, DataReliablePdu,
        EventReportReliablePdu, RecordQueryReliablePdu, RecordReliablePdu, RemoveEntityReliablePdu,
        SetDataReliablePdu, SetRecordReliablePdu, StartResumeReliablePdu, StopFreezeReliablePdu,
    },
    siso::{
        enums::{GriddedDataSampleType, IntercomControlRecordType, VariableRecordTypes},
        grouped_entity::{BasicGroundCombatVehicle, GroupedEntityDescription},
    },
    synthetic_environment::{
        ArealObjectStatePdu, EnvironmentalProcessPdu, GriddedDataPdu, LinearObjectStatePdu,
        PointObjectStatePdu,
    },
    warfare::{DetonationPdu, DirectedEnergyFirePdu, EntityDamageStatusPdu, FirePdu},
};

/// The octets of the header's length field
pub const LENGTH: std::ops::Range<usize> = 8..10;

/// A valid encoding of one PDU
pub struct Seed {
    pub name: String,
    pub bytes: Vec<u8>,
}

fn seed<P: Pdu>(what: &str, mut pdu: P) -> Seed {
    let name = std::any::type_name::<P>()
        .rsplit("::")
        .next()
        .unwrap_or_default();
    Seed {
        name: format!("{name} ({what})"),
        bytes: pdu
            .to_bytes()
            .unwrap_or_else(|e| panic!("{name} ({what}) does not encode: {e}")),
    }
}

/// A default PDU of every type, then PDUs whose lists, optional fields and
/// variable records are filled, so that their counts and lengths are on the wire.
pub fn seeds() -> Vec<Seed> {
    let mut seeds = defaults();
    seeds.extend(filled());
    seeds
}

fn defaults() -> Vec<Seed> {
    macro_rules! defaults {
        ($($pdu:ident),+ $(,)?) => {
            vec![$(seed("default", $pdu::new())),+]
        };
    }
    defaults![
        EntityStatePdu,
        FirePdu,
        DetonationPdu,
        CollisionPdu,
        ServiceRequestPdu,
        ResupplyOfferPdu,
        ResupplyReceivedPdu,
        ResupplyCancelPdu,
        RepairCompletePdu,
        RepairResponsePdu,
        CreateEntityPdu,
        RemoveEntityPdu,
        StartResumePdu,
        StopFreezePdu,
        AcknowledgePdu,
        ActionRequestPdu,
        ActionResponsePdu,
        DataQueryPdu,
        SetDataPdu,
        DataPdu,
        EventReportPdu,
        CommentPdu,
        ElectromagneticEmissionsPdu,
        DesignatorPdu,
        TransmitterPdu,
        SignalPdu,
        ReceiverPdu,
        IFFPdu,
        UnderwaterAcousticPdu,
        SupplementalEmissionPdu,
        IntercomSignalPdu,
        IntercomControlPdu,
        AggregateStatePdu,
        IsGroupOfPdu,
        TransferOwnershipPdu,
        IsPartOfPdu,
        MinefieldStatePdu,
        MinefieldQueryPdu,
        MinefieldDataPdu,
        MinefieldResponseNackPdu,
        EnvironmentalProcessPdu,
        GriddedDataPdu,
        PointObjectStatePdu,
        LinearObjectStatePdu,
        ArealObjectStatePdu,
        TimeSpacePositionInformationPdu,
        AppearancePdu,
        ArticulatedPartsPdu,
        LiveEntityFirePdu,
        LiveEntityDetonationPdu,
        CreateEntityReliablePdu,
        RemoveEntityReliablePdu,
        StartResumeReliablePdu,
        StopFreezeReliablePdu,
        AcknowledgeReliablePdu,
        ActionRequestReliablePdu,
        ActionResponseReliablePdu,
        DataQueryReliablePdu,
        SetDataReliablePdu,
        DataReliablePdu,
        EventReportReliablePdu,
        CommentReliablePdu,
        RecordReliablePdu,
        SetRecordReliablePdu,
        RecordQueryReliablePdu,
        CollisionElasticPdu,
        EntityStateUpdatePdu,
        DirectedEnergyFirePdu,
        EntityDamageStatusPdu,
        InformationOperationsActionPdu,
        InformationOperationsReportPdu,
        AttributePdu,
    ]
}

fn datums() -> (Vec<FixedDatumRecord>, Vec<VariableDatumRecord>) {
    let variable = VariableDatumRecord {
        length_bits: 40,
        value: vec![1, 2, 3, 4, 5],
        ..VariableDatumRecord::default()
    };
    (
        vec![FixedDatumRecord::default(); 2],
        vec![variable, VariableDatumRecord::default()],
    )
}

/// Fills the fixed and variable datum lists of the PDUs that carry them
macro_rules! with_datums {
    ($pdu:ty) => {{
        let mut pdu = <$pdu>::new();
        (pdu.fixed_datum_records, pdu.variable_datum_records) = datums();
        seed("datums", pdu)
    }};
}

fn record_sets() -> RecordSpecification {
    RecordSpecification::new(
        2,
        vec![
            RecordSpecificationElement::new(1, 2, 3, 2, vec![1, 2, 3, 4, 5, 6]),
            RecordSpecificationElement::new(4, 5, 1, 4, vec![7, 8, 9, 10]),
        ],
    )
}

fn standard_variable_records() -> StandardVariableSpecification {
    StandardVariableSpecification::new(
        2,
        vec![
            StandardVariableRecord::new(4000, 8, vec![]),
            StandardVariableRecord::new(4500, 16, vec![1, 2, 3, 4, 5, 6, 7, 8]),
        ],
    )
}

const fn point(x: f32) -> Vector {
    Vector {
        first_vector_component: x,
        second_vector_component: 0.0,
        third_vector_component: 0.0,
    }
}

fn full_mine(entity_number: u16, trip_wires: Vec<Vec<Vector>>) -> Mine {
    Mine {
        location: point(f32::from(entity_number)),
        entity_number,
        ground_burial_depth_offset: Some(1.0),
        water_burial_depth_offset: Some(2.0),
        snow_burial_depth_offset: Some(3.0),
        orientation: Some(EulerAngles::default()),
        thermal_contrast: Some(4.0),
        reflectance: Some(5.0),
        emplacement_time: Some(ClockTime::default()),
        fusing: Some(0x0102),
        scalar_detection_coefficients: Some(vec![7, 8]),
        paint_scheme: Some(3),
        trip_wires: Some(trip_wires),
    }
}

// Optional fields are set to their default values.
#[allow(clippy::too_many_lines, clippy::default_trait_access)]
fn filled() -> Vec<Seed> {
    let mut seeds = Vec::new();

    let mut pdu = EntityStatePdu::new();
    pdu.variable_parameter_records = vec![VariableParameter::default(); 3];
    seeds.push(seed("variable parameters", pdu));

    let mut pdu = EntityStateUpdatePdu::new();
    pdu.variable_parameter_records = vec![VariableParameter::default(); 2];
    seeds.push(seed("variable parameters", pdu));

    let mut pdu = ArticulatedPartsPdu::new();
    pdu.variable_parameter_records = vec![VariableParameter::default(); 2];
    seeds.push(seed("variable parameters", pdu));

    let mut pdu = DetonationPdu::new();
    pdu.variable_parameters = vec![VariableParameter::default(); 2];
    seeds.push(seed("variable parameters", pdu));

    let mut pdu = AttributePdu::new();
    pdu.attribute_record_sets = vec![
        AttributeRecordSet {
            attribute_records: vec![Attribute {
                record_specific_fields: vec![1, 2, 3],
                ..Attribute::default()
            }],
            ..AttributeRecordSet::default()
        };
        2
    ];
    seeds.push(seed("record sets", pdu));

    let mut pdu = AggregateStatePdu::new();
    pdu.aggregate_id_list = vec![AggregateIdentifier::default(); 1];
    pdu.entity_id_list = vec![EntityIdentifier::default(); 2];
    pdu.silent_aggregate_system_list = vec![SilentAggregateSystem::default(); 1];
    pdu.silent_entity_system_list = vec![SilentEntitySystem::default(); 2];
    pdu.variable_datum_list = datums().1;
    seeds.push(seed("lists", pdu));

    let mut pdu = IsGroupOfPdu::new();
    let vehicle =
        GroupedEntityDescription::BasicGroundCombatVehicle(BasicGroundCombatVehicle::default());
    pdu.grouped_entity_descriptions = vec![vehicle; 2];
    seeds.push(seed("grouped entities", pdu));

    let mut pdu = TransferOwnershipPdu::new();
    pdu.record_information = record_sets();
    seeds.push(seed("record sets", pdu));

    let mut pdu = RecordReliablePdu::new();
    pdu.record_sets = record_sets();
    seeds.push(seed("record sets", pdu));

    let mut pdu = SetRecordReliablePdu::new();
    pdu.record_sets = record_sets();
    seeds.push(seed("record sets", pdu));

    let mut pdu = RecordQueryReliablePdu::new();
    pdu.record_ids = vec![10, 20, 30];
    seeds.push(seed("record IDs", pdu));

    let mut pdu = InformationOperationsActionPdu::new();
    pdu.io_records = standard_variable_records();
    seeds.push(seed("records", pdu));

    let mut pdu = InformationOperationsReportPdu::new();
    pdu.io_records = standard_variable_records();
    seeds.push(seed("records", pdu));

    let mut pdu = DirectedEnergyFirePdu::new();
    pdu.de_records = standard_variable_records().standard_variable_records;
    seeds.push(seed("records", pdu));

    let mut pdu = EntityDamageStatusPdu::new();
    pdu.damage_descriptions = standard_variable_records().standard_variable_records;
    seeds.push(seed("records", pdu));

    let mut pdu = ServiceRequestPdu::new();
    pdu.supplies = vec![SupplyQuantity::default(); 2];
    seeds.push(seed("supplies", pdu));
    let mut pdu = ResupplyOfferPdu::new();
    pdu.supplies = vec![SupplyQuantity::default(); 2];
    seeds.push(seed("supplies", pdu));
    let mut pdu = ResupplyReceivedPdu::new();
    pdu.supplies = vec![SupplyQuantity::default(); 2];
    seeds.push(seed("supplies", pdu));

    seeds.extend([
        with_datums!(ActionRequestPdu),
        with_datums!(ActionResponsePdu),
        with_datums!(SetDataPdu),
        with_datums!(DataPdu),
        with_datums!(EventReportPdu),
        with_datums!(CommentPdu),
        with_datums!(ActionRequestReliablePdu),
        with_datums!(ActionResponseReliablePdu),
        with_datums!(SetDataReliablePdu),
        with_datums!(DataReliablePdu),
        with_datums!(EventReportReliablePdu),
        with_datums!(CommentReliablePdu),
    ]);

    let mut pdu = DataQueryPdu::new();
    let datum_ids = &mut pdu.data_query_data_specification;
    datum_ids.number_of_fixed_datums = 2;
    datum_ids.fixed_datums = vec![VariableRecordTypes::default(); 2];
    datum_ids.number_of_variable_datums = 1;
    datum_ids.variable_datums = vec![VariableRecordTypes::default(); 1];
    seeds.push(seed("datum IDs", pdu));

    let mut pdu = DataQueryReliablePdu::new();
    pdu.fixed_datum_ids = vec![VariableRecordTypes::default(); 2];
    pdu.variable_datum_ids = vec![VariableRecordTypes::default(); 1];
    seeds.push(seed("datum IDs", pdu));

    let mut pdu = ElectromagneticEmissionsPdu::new();
    let beam = ElectromagneticEmissionBeamData {
        track_jam_targets: vec![TrackJamData::default(); 2],
        ..ElectromagneticEmissionBeamData::default()
    };
    pdu.systems = vec![
        ElectromagneticEmissionSystemData {
            beam_data_records: vec![beam; 2],
            ..ElectromagneticEmissionSystemData::default()
        },
        ElectromagneticEmissionSystemData::default(),
    ];
    seeds.push(seed("systems", pdu));

    let mut pdu = UnderwaterAcousticPdu::new();
    pdu.shaft_rpms = vec![ShaftRPMs::default(); 1];
    pdu.apa_data = vec![ApaData::default(); 2];
    pdu.emitter_systems = vec![
        AcousticEmitterSystemData {
            beam_records: vec![AcousticBeamData::default(); 2],
            ..AcousticEmitterSystemData::default()
        };
        2
    ];
    seeds.push(seed("systems", pdu));

    let mut pdu = SupplementalEmissionPdu::new();
    pdu.propulsion_system_data = vec![PropulsionSystemData::default(); 2];
    pdu.vectoring_nozzle_system_data = vec![VectoringNozzleSystemData::default(); 2];
    seeds.push(seed("systems", pdu));

    let mut pdu = IFFPdu::new();
    pdu.layers.layer_2 = Some(IffLayer2 {
        iff_parameters: vec![IFFFundamentalParameterData::default(); 2],
        ..IffLayer2::default()
    });
    seeds.push(seed("layer 2", pdu));

    let mut pdu = TransmitterPdu::new();
    pdu.modulation_parameters = Some(ModulationParameters {
        record_specific_fields: vec![1, 2, 3],
    });
    pdu.antenna_pattern = Some(BeamAntennaPattern::default());
    pdu.variable_transmitter_parameters = vec![
        VariableTransmitterParameters {
            record_type: VariableRecordTypes::default(),
            record_specific_fields: vec![4],
            ..VariableTransmitterParameters::default()
        };
        2
    ];
    seeds.push(seed("modulation, antenna and records", pdu));

    let mut pdu = SignalPdu::new();
    pdu.data = vec![0xAB; 5];
    seeds.push(seed("data", pdu));

    let mut pdu = IntercomSignalPdu::new();
    pdu.data = vec![1, 2, 3, 4, 5, 6, 7];
    seeds.push(seed("data", pdu));

    let mut pdu = IntercomControlPdu::new();
    pdu.intercom_parameters = vec![
        IntercomCommunicationsParameters::new(
            IntercomControlRecordType::default(),
            vec![1, 2, 3, 4, 5],
        ),
        IntercomCommunicationsParameters::new(IntercomControlRecordType::default(), vec![9; 4]),
    ];
    seeds.push(seed("parameters", pdu));

    let mut pdu = MinefieldStatePdu::new();
    pdu.perimeter_points = vec![Point::default(); 2];
    pdu.mine_type = vec![EntityType::default(); 2];
    seeds.push(seed("perimeter and mine types", pdu));

    let mut pdu = MinefieldQueryPdu::new();
    pdu.requested_perimeter_points = vec![Point::default(); 2];
    pdu.sensor_types = vec![0x0101];
    seeds.push(seed("perimeter and sensors", pdu));

    let mut pdu = MinefieldDataPdu::new();
    pdu.sensor_types = vec![1, 2];
    pdu.mines = vec![
        full_mine(1, vec![vec![point(1.0)], vec![point(2.0), point(3.0)]]),
        full_mine(2, vec![]),
    ];
    seeds.push(seed("mines with every field", pdu));

    let mut pdu = MinefieldResponseNackPdu::new();
    pdu.missing_pdu_sequence_numbers = vec![7, 8, 9];
    seeds.push(seed("missing PDUs", pdu));

    let mut pdu = EnvironmentalProcessPdu::new();
    pdu.environment_records = vec![Environment::default(); 2];
    seeds.push(seed("records", pdu));

    let mut pdu = GriddedDataPdu::new();
    pdu.grid_axis_descriptors = vec![
        GridAxisDescriptor {
            data: GridAxisType::FixedSpacing {
                number_of_points_on_x_axis: 10,
                initial_index: 1,
            },
            ..GridAxisDescriptor::default()
        },
        GridAxisDescriptor {
            data: GridAxisType::VariableSpacing {
                initial_index: 0,
                coordinate_scale_x: 0.5,
                coordinate_offset_x: 2.0,
                x_values: vec![1, 2, 3],
            },
            ..GridAxisDescriptor::default()
        },
    ];
    pdu.grid_data_list = [
        DataRepresentationType::Type0 {
            data_values: vec![1],
        },
        DataRepresentationType::Type1 {
            field_scale: 2.0,
            field_offset: 1.0,
            data_values: vec![5, 6, 7],
        },
        DataRepresentationType::Type2 {
            data_values: vec![9.5],
        },
    ]
    .into_iter()
    .map(|data| GridData {
        sample_type: GriddedDataSampleType::NotSpecified,
        data,
        ..GridData::default()
    })
    .collect();
    seeds.push(seed("axes and records", pdu));

    let mut pdu = LinearObjectStatePdu::new();
    pdu.linear_segment_parameters = vec![LinearSegmentParameter::default(); 2];
    seeds.push(seed("segments", pdu));

    let mut pdu = ArealObjectStatePdu::new();
    pdu.object_location = vec![WorldCoordinates::default(); 3];
    seeds.push(seed("points", pdu));

    let mut pdu = TimeSpacePositionInformationPdu::new();
    pdu.entity_linear_velocity = Some(Default::default());
    pdu.entity_orientation = Some(Default::default());
    pdu.position_error = Some(Default::default());
    pdu.orientation_error = Some(Default::default());
    pdu.dead_reckoning_parameters = Some(Default::default());
    pdu.measured_speed = Some(Default::default());
    pdu.system_specific_data = Some(vec![1, 2, 3]);
    seeds.push(seed("every optional field", pdu));

    let mut pdu = AppearancePdu::new();
    pdu.appearance_flags2 = Some(Default::default());
    pdu.force_id = Some(Default::default());
    pdu.entity_type = Some(EntityType::default());
    pdu.alternate_entity_type = Some(EntityType::default());
    pdu.entity_marking = Some(Default::default());
    pdu.capabilities = Some(Default::default());
    pdu.appearance_visual = Some(Default::default());
    pdu.appearance_ir = Some(Default::default());
    pdu.appearance_em = Some(Default::default());
    pdu.appearance_audio = Some(Default::default());
    seeds.push(seed("every optional field", pdu));

    let mut pdu = LiveEntityFirePdu::new();
    pdu.target_live_entity_id = Some(Default::default());
    pdu.munition_live_entity_id = Some(Default::default());
    pdu.location = Some(Default::default());
    seeds.push(seed("every optional field", pdu));

    for in_world in [true, false] {
        let mut pdu = LiveEntityDetonationPdu::new();
        pdu.flags_2 = Some(Default::default());
        pdu.target_live_entity_id = Some(Default::default());
        pdu.munition_live_entity_id = Some(Default::default());
        pdu.event_id = Some(Default::default());
        pdu.munition_orientation = Some(Default::default());
        if in_world {
            pdu.location_in_world_coordinates = Some(Default::default());
            seeds.push(seed("optional fields, world location", pdu));
        } else {
            pdu.location_in_world_coordinates = None;
            pdu.location_in_entity_coordinates = Some(Default::default());
            seeds.push(seed("optional fields, entity location", pdu));
        }
    }

    seeds
}

/// Sets the header's length field
pub fn set_length(bytes: &mut [u8], length: usize) {
    let length = u16::try_from(length).unwrap_or(u16::MAX);
    if let Some(field) = bytes.get_mut(LENGTH) {
        field.copy_from_slice(&length.to_be_bytes());
    }
}

/// The values every field width is set to: zero, the largest value, the top bit
/// alone, and the counts on either side of the crate's 8192-element limit
pub fn extremes(width: usize) -> Vec<Vec<u8>> {
    let mut values = vec![vec![0; width], vec![0xFF; width]];
    let mut top = vec![0; width];
    top[0] = 0x80;
    values.push(top);
    for limit in [8192_u32, 8193] {
        let be = limit.to_be_bytes();
        if width >= 2 {
            let mut value = vec![0; width];
            let start = width - 2;
            value[start..].copy_from_slice(&be[2..]);
            values.push(value);
        }
    }
    values
}

/// A small deterministic pseudo-random generator (xorshift64)
pub struct Rng(u64);

impl Rng {
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub const fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A number in `0..bound`, or 0 when `bound` is 0
    pub fn below(&mut self, bound: usize) -> usize {
        let bound = u64::try_from(bound).unwrap_or(u64::MAX);
        if bound == 0 {
            0
        } else {
            usize::try_from(self.next() % bound).unwrap_or(0)
        }
    }

    pub const fn octet(&mut self) -> u8 {
        self.next().to_be_bytes()[7]
    }
}

/// The datagram as hexadecimal, to reproduce a failure
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut hex, b| {
        let _ = write!(hex, "{b:02x}");
        hex
    })
}

/// Every PDU type the standard defines, except Other
pub fn defined_pdu_types() -> Vec<u8> {
    use num_traits::FromPrimitive;
    (1..=u8::MAX)
        .filter(|&octet| PduType::from_u8(octet).is_some())
        .collect()
}
