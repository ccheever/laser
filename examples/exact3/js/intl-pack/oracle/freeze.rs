// The only source of immutable CLDR fields is ICU4X. K requests a marker
// by its data identifier and drives the iterator. This binding has no
// dependency on the Exact3 packer, its marker schedule or its BlobBuilder.
extern crate alloc;
use icu_provider::prelude::*;
use serde::Serialize;

#[allow(dead_code)]
mod k {
    include!(env!("K_PROVIDER"));
}
use k::host::Session;
include!("fields.inc");

mod icu {
    pub use icu_calendar as calendar;
    pub use icu_casemap as casemap;
    pub use icu_collator as collator;
    pub use icu_collections as collections;
    pub use icu_datetime as datetime;
    pub use icu_decimal as decimal;
    pub use icu_experimental as experimental;
    pub use icu_list as list;
    pub mod locale {
        pub use icu_locale_fallback as fallback;
    }
    pub use icu_normalizer as normalizer;
    pub use icu_plurals as plurals;
    pub use icu_time as time;
}

fn id<M: DataMarker>() -> u32 {
    u32::from_le_bytes(M::INFO.id.hashed().to_bytes())
}

fn lend<M: DataMarker, P: DataProvider<M>>(
    s: &mut Session,
    provider: &P,
    request: DataRequest,
    locale: &str,
    attr: &str,
) where
    for<'a> <M::DataStruct as yoke::Yokeable<'a>>::Output: Serialize,
{
    let resp = provider.load(request).unwrap();
    let checksum = resp.metadata.checksum;
    assert!(s
        .begin(
            0,
            locale.as_bytes(),
            attr.as_bytes(),
            checksum.is_some(),
            checksum.unwrap_or_default()
        )
        .unwrap());
    resp.payload.get().serialize(&mut Fields(s)).unwrap();
    assert!(s.end_row(0).unwrap());
}

fn singleton<M: DataMarker, P: DataProvider<M>>(s: &mut Session, provider: &P)
where
    for<'a> <M::DataStruct as yoke::Yokeable<'a>>::Output: Serialize,
{
    assert!(s.marker(0, id::<M>(), M::INFO.is_singleton, 1).unwrap());
    lend::<M, _>(s, provider, DataRequest::default(), "", "");
}

fn iterable<M: DataMarker, P: IterableDataProvider<M> + DataProvider<M>>(
    s: &mut Session,
    provider: &P,
) where
    for<'a> <M::DataStruct as yoke::Yokeable<'a>>::Output: Serialize,
{
    let mut ids = provider.iter_ids().unwrap().into_iter();
    assert!(s
        .marker(
            0,
            id::<M>(),
            M::INFO.is_singleton,
            ids.len().try_into().unwrap()
        )
        .unwrap());
    while s.pending(0).unwrap() != 0 {
        let ident = ids.next().unwrap();
        let req = DataRequest {
            id: ident.as_borrowed(),
            ..Default::default()
        };
        lend::<M, _>(
            s,
            provider,
            req,
            &ident.locale.to_string(),
            ident.marker_attributes.as_str(),
        );
    }
    assert!(ids.next().is_none());
}

// Bind foreign monomorphizations, grouped by the ICU data crate. The order
// of these declarations has no bearing on the exported record sequence.
macro_rules! bind {
    ($module:ident, $data:ident, $($kind:ident $binding:ident => $marker:path),+ $(,)?) => {
        mod $module {
            use super::*;
            use $data::*;
            pub struct Data;
            make_provider!(Data);
            $(bind!(@install $kind $binding);)+
            pub fn visit(s: &mut Session, hash: u32) -> bool {
                $(if hash == id::<$marker>() {
                    $kind::<$marker,_>(s, &Data);
                    return true;
                })+
                false
            }
        }
    };
    (@install singleton $binding:ident) => { $binding!(Data); };
    (@install iterable $binding:ident) => { $binding!(Data, ITER); };
}

use icu_datetime::provider::names::*;
use icu_datetime::provider::semantic_skeletons::*;
use icu_datetime::provider::time_zones::*;
use icu_experimental::relativetime::provider::*;

bind!(baked_calendar, icu_calendar_data,
    iterable impl_calendar_preferred_v1 => icu_calendar::provider::CalendarPreferredV1,
    iterable impl_calendar_week_v1 => icu_calendar::provider::CalendarWeekV1,
    singleton impl_calendar_japanese_modern_v1 => icu_calendar::provider::CalendarJapaneseModernV1,
);
bind!(baked_casemap, icu_casemap_data,
    singleton impl_case_map_unfold_v1 => icu_casemap::provider::CaseMapUnfoldV1,
    singleton impl_case_map_v1 => icu_casemap::provider::CaseMapV1,
);
bind!(baked_collator, icu_collator_data,
    iterable impl_collation_diacritics_v1 => icu_collator::provider::CollationDiacriticsV1,
    iterable impl_collation_metadata_v1 => icu_collator::provider::CollationMetadataV1,
    iterable impl_collation_reordering_v1 => icu_collator::provider::CollationReorderingV1,
    iterable impl_collation_tailoring_v1 => icu_collator::provider::CollationTailoringV1,
    singleton impl_collation_jamo_v1 => icu_collator::provider::CollationJamoV1,
    singleton impl_collation_root_v1 => icu_collator::provider::CollationRootV1,
    singleton impl_collation_special_primaries_v1 => icu_collator::provider::CollationSpecialPrimariesV1,
);
bind!(baked_datetime, icu_datetime_data,
    iterable impl_datetime_names_dayperiod_v1 => DatetimeNamesDayperiodV1,
    iterable impl_datetime_names_month_buddhist_v1 => DatetimeNamesMonthBuddhistV1,
    iterable impl_datetime_names_month_chinese_v1 => DatetimeNamesMonthChineseV1,
    iterable impl_datetime_names_month_coptic_v1 => DatetimeNamesMonthCopticV1,
    iterable impl_datetime_names_month_dangi_v1 => DatetimeNamesMonthDangiV1,
    iterable impl_datetime_names_month_ethiopian_v1 => DatetimeNamesMonthEthiopianV1,
    iterable impl_datetime_names_month_gregorian_v1 => DatetimeNamesMonthGregorianV1,
    iterable impl_datetime_names_month_hebrew_v1 => DatetimeNamesMonthHebrewV1,
    iterable impl_datetime_names_month_hijri_v1 => DatetimeNamesMonthHijriV1,
    iterable impl_datetime_names_month_indian_v1 => DatetimeNamesMonthIndianV1,
    iterable impl_datetime_names_month_japanese_v1 => DatetimeNamesMonthJapaneseV1,
    iterable impl_datetime_names_month_persian_v1 => DatetimeNamesMonthPersianV1,
    iterable impl_datetime_names_month_roc_v1 => DatetimeNamesMonthRocV1,
    iterable impl_datetime_names_weekday_v1 => DatetimeNamesWeekdayV1,
    iterable impl_datetime_names_year_buddhist_v1 => DatetimeNamesYearBuddhistV1,
    iterable impl_datetime_names_year_chinese_v1 => DatetimeNamesYearChineseV1,
    iterable impl_datetime_names_year_coptic_v1 => DatetimeNamesYearCopticV1,
    iterable impl_datetime_names_year_dangi_v1 => DatetimeNamesYearDangiV1,
    iterable impl_datetime_names_year_ethiopian_v1 => DatetimeNamesYearEthiopianV1,
    iterable impl_datetime_names_year_gregorian_v1 => DatetimeNamesYearGregorianV1,
    iterable impl_datetime_names_year_hebrew_v1 => DatetimeNamesYearHebrewV1,
    iterable impl_datetime_names_year_hijri_v1 => DatetimeNamesYearHijriV1,
    iterable impl_datetime_names_year_indian_v1 => DatetimeNamesYearIndianV1,
    iterable impl_datetime_names_year_japanese_v1 => DatetimeNamesYearJapaneseV1,
    iterable impl_datetime_names_year_persian_v1 => DatetimeNamesYearPersianV1,
    iterable impl_datetime_names_year_roc_v1 => DatetimeNamesYearRocV1,
    iterable impl_datetime_patterns_date_buddhist_v1 => DatetimePatternsDateBuddhistV1,
    iterable impl_datetime_patterns_date_chinese_v1 => DatetimePatternsDateChineseV1,
    iterable impl_datetime_patterns_date_coptic_v1 => DatetimePatternsDateCopticV1,
    iterable impl_datetime_patterns_date_dangi_v1 => DatetimePatternsDateDangiV1,
    iterable impl_datetime_patterns_date_ethiopian_v1 => DatetimePatternsDateEthiopianV1,
    iterable impl_datetime_patterns_date_gregorian_v1 => DatetimePatternsDateGregorianV1,
    iterable impl_datetime_patterns_date_hebrew_v1 => DatetimePatternsDateHebrewV1,
    iterable impl_datetime_patterns_date_hijri_v1 => DatetimePatternsDateHijriV1,
    iterable impl_datetime_patterns_date_indian_v1 => DatetimePatternsDateIndianV1,
    iterable impl_datetime_patterns_date_japanese_v1 => DatetimePatternsDateJapaneseV1,
    iterable impl_datetime_patterns_date_persian_v1 => DatetimePatternsDatePersianV1,
    iterable impl_datetime_patterns_date_roc_v1 => DatetimePatternsDateRocV1,
    iterable impl_datetime_patterns_glue_v1 => DatetimePatternsGlueV1,
    iterable impl_datetime_patterns_time_v1 => DatetimePatternsTimeV1,
    iterable impl_timezone_names_essentials_v1 => TimezoneNamesEssentialsV1,
    iterable impl_timezone_names_specific_short_v1 => TimezoneNamesSpecificShortV1,
);
bind!(baked_decimal, icu_decimal_data,
    iterable impl_decimal_compact_long_v1 => icu_decimal::provider::DecimalCompactLongV1,
    iterable impl_decimal_compact_short_v1 => icu_decimal::provider::DecimalCompactShortV1,
    iterable impl_decimal_digits_v1 => icu_decimal::provider::DecimalDigitsV1,
    iterable impl_decimal_symbols_v1 => icu_decimal::provider::DecimalSymbolsV1,
);
bind!(baked_experimental, icu_experimental_data,
    iterable impl_currency_decimal_symbols_v1 => icu_experimental::dimension::provider::currency::symbols::CurrencyDecimalSymbolsV1,
    iterable impl_currency_essentials_v1 => icu_experimental::dimension::provider::currency::essentials::CurrencyEssentialsV1,
    iterable impl_currency_patterns_data_v1 => icu_experimental::dimension::provider::currency::patterns::CurrencyPatternsDataV1,
    iterable impl_currency_symbols_v1 => icu_experimental::dimension::provider::currency::symbols::CurrencySymbolsV1,
    iterable impl_datetime_relative_day_long_v1 => DatetimeRelativeDayLongV1,
    iterable impl_datetime_relative_day_narrow_v1 => DatetimeRelativeDayNarrowV1,
    iterable impl_datetime_relative_day_short_v1 => DatetimeRelativeDayShortV1,
    iterable impl_datetime_relative_hour_long_v1 => DatetimeRelativeHourLongV1,
    iterable impl_datetime_relative_hour_narrow_v1 => DatetimeRelativeHourNarrowV1,
    iterable impl_datetime_relative_hour_short_v1 => DatetimeRelativeHourShortV1,
    iterable impl_datetime_relative_minute_long_v1 => DatetimeRelativeMinuteLongV1,
    iterable impl_datetime_relative_minute_narrow_v1 => DatetimeRelativeMinuteNarrowV1,
    iterable impl_datetime_relative_minute_short_v1 => DatetimeRelativeMinuteShortV1,
    iterable impl_datetime_relative_month_long_v1 => DatetimeRelativeMonthLongV1,
    iterable impl_datetime_relative_month_narrow_v1 => DatetimeRelativeMonthNarrowV1,
    iterable impl_datetime_relative_month_short_v1 => DatetimeRelativeMonthShortV1,
    iterable impl_datetime_relative_quarter_long_v1 => DatetimeRelativeQuarterLongV1,
    iterable impl_datetime_relative_quarter_narrow_v1 => DatetimeRelativeQuarterNarrowV1,
    iterable impl_datetime_relative_quarter_short_v1 => DatetimeRelativeQuarterShortV1,
    iterable impl_datetime_relative_second_long_v1 => DatetimeRelativeSecondLongV1,
    iterable impl_datetime_relative_second_narrow_v1 => DatetimeRelativeSecondNarrowV1,
    iterable impl_datetime_relative_second_short_v1 => DatetimeRelativeSecondShortV1,
    iterable impl_datetime_relative_week_long_v1 => DatetimeRelativeWeekLongV1,
    iterable impl_datetime_relative_week_narrow_v1 => DatetimeRelativeWeekNarrowV1,
    iterable impl_datetime_relative_week_short_v1 => DatetimeRelativeWeekShortV1,
    iterable impl_datetime_relative_year_long_v1 => DatetimeRelativeYearLongV1,
    iterable impl_datetime_relative_year_narrow_v1 => DatetimeRelativeYearNarrowV1,
    iterable impl_datetime_relative_year_short_v1 => DatetimeRelativeYearShortV1,
    iterable impl_decimal_percent_v1 => icu_experimental::dimension::provider::percent::DecimalPercentV1,
    singleton impl_currency_fractions_v1 => icu_experimental::dimension::provider::currency::fractions::CurrencyFractionsV1,
);
bind!(baked_fallback, icu_locale_fallback_data,
    singleton impl_locale_likely_subtags_language_v1 => icu_locale_fallback::provider::LocaleLikelySubtagsLanguageV1,
    singleton impl_locale_parents_v1 => icu_locale_fallback::provider::LocaleParentsV1,
);
bind!(baked_list, icu_list_data,
    iterable impl_list_and_v1 => icu_list::provider::ListAndV1,
    iterable impl_list_or_v1 => icu_list::provider::ListOrV1,
    iterable impl_list_unit_v1 => icu_list::provider::ListUnitV1,
);
bind!(baked_normalizer, icu_normalizer_data,
    singleton impl_normalizer_nfd_data_v1 => icu_normalizer::provider::NormalizerNfdDataV1,
    singleton impl_normalizer_nfd_supplement_v1 => icu_normalizer::provider::NormalizerNfdSupplementV1,
    singleton impl_normalizer_nfd_tables_v1 => icu_normalizer::provider::NormalizerNfdTablesV1,
);
bind!(baked_plurals, icu_plurals_data,
    iterable impl_plurals_cardinal_v1 => icu_plurals::provider::PluralsCardinalV1,
    iterable impl_plurals_ordinal_v1 => icu_plurals::provider::PluralsOrdinalV1,
);
bind!(baked_time, icu_time_data,
    singleton impl_timezone_identifiers_iana_core_v1 => icu_time::provider::iana::TimezoneIdentifiersIanaCoreV1,
    singleton impl_timezone_identifiers_iana_extended_v1 => icu_time::provider::iana::TimezoneIdentifiersIanaExtendedV1,
    singleton impl_timezone_periods_v1 => icu_time::provider::TimezonePeriodsV1,
);

fn main() {
    for (coll, path) in [(false, "base.records"), (true, "collation.records")] {
        let mut s = Session::new(1).unwrap();
        s.create(0).unwrap();
        assert!(s.start(0, coll).unwrap());
        loop {
            let hash = s.request(0).unwrap();
            if hash == 0 {
                break;
            }
            assert!(
                baked_calendar::visit(&mut s, hash)
                    || baked_casemap::visit(&mut s, hash)
                    || baked_collator::visit(&mut s, hash)
                    || baked_datetime::visit(&mut s, hash)
                    || baked_decimal::visit(&mut s, hash)
                    || baked_experimental::visit(&mut s, hash)
                    || baked_fallback::visit(&mut s, hash)
                    || baked_list::visit(&mut s, hash)
                    || baked_normalizer::visit(&mut s, hash)
                    || baked_plurals::visit(&mut s, hash)
                    || baked_time::visit(&mut s, hash),
                "unbound ICU marker {hash:08x}"
            );
            assert!(s.end_marker(0).unwrap());
        }
        let mut wire = vec![0; s.size(0).unwrap() as usize];
        assert!(!wire.is_empty() && s.read(0, &mut wire).unwrap());
        std::fs::write(path, wire).unwrap();
    }
}
