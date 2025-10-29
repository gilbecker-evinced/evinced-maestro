#![warn(clippy::pedantic)]

use std::{mem::ManuallyDrop, ptr::NonNull};

use jni::{objects::JObject, sys::jstring, JNIEnv};

mod engine_builder_jni;
mod engine_jni;
mod license_manager_jni;
mod tracing_init;

pub(crate) fn new_java_string(env: &JNIEnv, s: &str) -> Result<jstring, jstring> {
    match env.new_string(s) {
        Ok(s) => Ok(s.into_inner()),
        Err(_) => Err(JObject::null().into_inner()),
    }
}

unsafe fn from_nonnull_ptr<T>(ptr: *mut T) -> ManuallyDrop<Box<T>> {
    let ptr = NonNull::new(ptr).expect("Pointer is null.").as_ptr();

    ManuallyDrop::new(Box::from_raw(ptr))
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, io::Cursor};

    use a11y_validator::domain::{
        evinced_config::{EvincedConfig, ReportFilter, SeverityFilter},
        id_name::IdName,
        problem::IssueType,
        raw_rule_config::RawRuleConfig,
        rule_options::{color_contrast::ColorContrast, tappable_area::TappableArea},
        rules_config::RulesConfig,
        screenshot_options::ScreenshotOption,
    };
    use bindings_common::entities::InitOptions;
    use serde::Deserialize;
    use serde_json::{json, Value as JsonValue};

    fn init_options_json_value_example() -> JsonValue {
        json!({
          "evincedConfig": {
            "excludeFilters": [
              {
                "severities": [
                  {
                    "id": "3c68eb41-9227-481d-8eec-9dc8956b19c4",
                    "name": "Critical"
                  },
                  {
                    "id": "778e3252-7359-4bd9-92d6-976d77e1dfd6",
                    "name": "Best Practice"
                  }
                ]
              }
            ],
            "includeFilters": [
              {
                "elements": [],
                "issueTypes": [
                  {
                    "id": "69ab72aa-59be-43ad-b622-4bb686aace81",
                    "name": "Tappable Area"
                  },
                  {
                    "id": "094ee482-d97a-474c-b8eb-1d8e787e1144",
                    "name": "Color Contrast"
                  }
                ]
              }
            ]
          },
          "additionalOptions": {},
          "outputDir": "customOutDir",
          "reportName": "customReportName",
          "rulesConfig": [
            {
              "enabled": true,
              "name": {
                "id": "094ee482-d97a-474c-b8eb-1d8e787e1144",
                "name": "Color Contrast"
              },
              "options": {
                "contrastRatioNormalText": 4.5,
                "contrastRatioLargeText": 2.9,
              }
            },
            {
                "enabled": true,
                "name": {
                  "id": "69ab72aa-59be-43ad-b622-4bb686aace81",
                  "name": "Tappable Area"
                },
                "options": {
                  "tappableAreaDimensions": 30.0,
                  "tappableAreaDimensionsOnEdge": null,
                }
            }
          ],
          "screenshotOption": "base64"
        })
    }

    #[allow(clippy::too_many_lines)]
    fn init_options_example() -> InitOptions<'static> {
        InitOptions {
            additional_options: HashMap::default(),
            evinced_config: EvincedConfig::new(
                vec![Some(ReportFilter {
                    elements: vec![],
                    severity_filters: vec![
                        SeverityFilter {
                            id: Some("3c68eb41-9227-481d-8eec-9dc8956b19c4".to_string()),
                            name: Some("Critical".to_string()),
                        },
                        SeverityFilter {
                            id: Some("778e3252-7359-4bd9-92d6-976d77e1dfd6".to_string()),
                            name: Some("Best Practice".to_string()),
                        },
                    ],
                    ..ReportFilter::default()
                })]
                    .into(),
                vec![Some(ReportFilter {
                    issue_type_filters: vec![
                        IssueType::from_id("69ab72aa-59be-43ad-b622-4bb686aace81").unwrap(),
                        IssueType::from_id("094ee482-d97a-474c-b8eb-1d8e787e1144").unwrap(),
                    ],
                    elements: vec![],
                    ..ReportFilter::default()
                })]
                    .into(),
            ),
            screenshot_option: ScreenshotOption::Base64,
            rules_config: RulesConfig::new(vec![
                RawRuleConfig {
                    name: IdName {
                        id: Some("094ee482-d97a-474c-b8eb-1d8e787e1144".to_string()),
                        name: Some("Color Contrast".to_string()),
                    },
                    enabled: true,
                    options: ColorContrast::new(None, Some(4.5), Some(2.9), None).into(),
                },
                RawRuleConfig {
                    name: IdName {
                        id: Some("69ab72aa-59be-43ad-b622-4bb686aace81".to_string()),
                        name: Some("Tappable Area".to_string()),
                    },
                    enabled: true,
                    options: TappableArea::new(Some(30.0), None).into(),
                },
            ]),
            ..InitOptions::default()
        }
    }

    // this ensures that the json sample in the macros above is consistent with the structure below it
    #[test]
    fn validate_init_options_example() {
        let pretty = serde_json::to_string_pretty(&init_options_json_value_example()).unwrap();

        let deserializer = &mut serde_json::Deserializer::from_reader(Cursor::new(&pretty));
        let object_from_value = InitOptions::deserialize(deserializer).unwrap();
        assert_eq!(init_options_example(), object_from_value);
    }
}
