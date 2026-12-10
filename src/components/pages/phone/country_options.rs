use phonenumber::country;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CountryOption {
    pub(super) id: country::Id,
    pub(super) name: &'static str,
    pub(super) calling_code: u16,
}

impl std::fmt::Display for CountryOption {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} (+{})", self.name, self.calling_code)
    }
}

pub(super) const COUNTRIES: &[CountryOption] = &[
    CountryOption {
        id: country::AC,
        name: "Ascension Island",
        calling_code: 247,
    },
    CountryOption {
        id: country::AD,
        name: "Andorra",
        calling_code: 376,
    },
    CountryOption {
        id: country::AE,
        name: "United Arab Emirates",
        calling_code: 971,
    },
    CountryOption {
        id: country::AF,
        name: "Afghanistan",
        calling_code: 93,
    },
    CountryOption {
        id: country::AG,
        name: "Antigua and Barbuda",
        calling_code: 1,
    },
    CountryOption {
        id: country::AI,
        name: "Anguilla",
        calling_code: 1,
    },
    CountryOption {
        id: country::AL,
        name: "Albania",
        calling_code: 355,
    },
    CountryOption {
        id: country::AM,
        name: "Armenia",
        calling_code: 374,
    },
    CountryOption {
        id: country::AO,
        name: "Angola",
        calling_code: 244,
    },
    CountryOption {
        id: country::AR,
        name: "Argentina",
        calling_code: 54,
    },
    CountryOption {
        id: country::AS,
        name: "American Samoa",
        calling_code: 1,
    },
    CountryOption {
        id: country::AT,
        name: "Austria",
        calling_code: 43,
    },
    CountryOption {
        id: country::AU,
        name: "Australia",
        calling_code: 61,
    },
    CountryOption {
        id: country::AW,
        name: "Aruba",
        calling_code: 297,
    },
    CountryOption {
        id: country::AX,
        name: "Åland Islands",
        calling_code: 358,
    },
    CountryOption {
        id: country::AZ,
        name: "Azerbaijan",
        calling_code: 994,
    },
    CountryOption {
        id: country::BA,
        name: "Bosnia and Herzegovina",
        calling_code: 387,
    },
    CountryOption {
        id: country::BB,
        name: "Barbados",
        calling_code: 1,
    },
    CountryOption {
        id: country::BD,
        name: "Bangladesh",
        calling_code: 880,
    },
    CountryOption {
        id: country::BE,
        name: "Belgium",
        calling_code: 32,
    },
    CountryOption {
        id: country::BF,
        name: "Burkina Faso",
        calling_code: 226,
    },
    CountryOption {
        id: country::BG,
        name: "Bulgaria",
        calling_code: 359,
    },
    CountryOption {
        id: country::BH,
        name: "Bahrain",
        calling_code: 973,
    },
    CountryOption {
        id: country::BI,
        name: "Burundi",
        calling_code: 257,
    },
    CountryOption {
        id: country::BJ,
        name: "Benin",
        calling_code: 229,
    },
    CountryOption {
        id: country::BL,
        name: "Saint Barthélemy",
        calling_code: 590,
    },
    CountryOption {
        id: country::BM,
        name: "Bermuda",
        calling_code: 1,
    },
    CountryOption {
        id: country::BN,
        name: "Brunei Darussalam",
        calling_code: 673,
    },
    CountryOption {
        id: country::BO,
        name: "Bolivia, Plurinational State of",
        calling_code: 591,
    },
    CountryOption {
        id: country::BQ,
        name: "Bonaire, Sint Eustatius and Saba",
        calling_code: 599,
    },
    CountryOption {
        id: country::BR,
        name: "Brazil",
        calling_code: 55,
    },
    CountryOption {
        id: country::BS,
        name: "Bahamas",
        calling_code: 1,
    },
    CountryOption {
        id: country::BT,
        name: "Bhutan",
        calling_code: 975,
    },
    CountryOption {
        id: country::BW,
        name: "Botswana",
        calling_code: 267,
    },
    CountryOption {
        id: country::BY,
        name: "Belarus",
        calling_code: 375,
    },
    CountryOption {
        id: country::BZ,
        name: "Belize",
        calling_code: 501,
    },
    CountryOption {
        id: country::CA,
        name: "Canada",
        calling_code: 1,
    },
    CountryOption {
        id: country::CC,
        name: "Cocos (Keeling) Islands",
        calling_code: 61,
    },
    CountryOption {
        id: country::CD,
        name: "Congo, The Democratic Republic of the",
        calling_code: 243,
    },
    CountryOption {
        id: country::CF,
        name: "Central African Republic",
        calling_code: 236,
    },
    CountryOption {
        id: country::CG,
        name: "Congo",
        calling_code: 242,
    },
    CountryOption {
        id: country::CH,
        name: "Switzerland",
        calling_code: 41,
    },
    CountryOption {
        id: country::CI,
        name: "Côte d'Ivoire",
        calling_code: 225,
    },
    CountryOption {
        id: country::CK,
        name: "Cook Islands",
        calling_code: 682,
    },
    CountryOption {
        id: country::CL,
        name: "Chile",
        calling_code: 56,
    },
    CountryOption {
        id: country::CM,
        name: "Cameroon",
        calling_code: 237,
    },
    CountryOption {
        id: country::CN,
        name: "China",
        calling_code: 86,
    },
    CountryOption {
        id: country::CO,
        name: "Colombia",
        calling_code: 57,
    },
    CountryOption {
        id: country::CR,
        name: "Costa Rica",
        calling_code: 506,
    },
    CountryOption {
        id: country::CU,
        name: "Cuba",
        calling_code: 53,
    },
    CountryOption {
        id: country::CV,
        name: "Cabo Verde",
        calling_code: 238,
    },
    CountryOption {
        id: country::CW,
        name: "Curaçao",
        calling_code: 599,
    },
    CountryOption {
        id: country::CX,
        name: "Christmas Island",
        calling_code: 61,
    },
    CountryOption {
        id: country::CY,
        name: "Cyprus",
        calling_code: 357,
    },
    CountryOption {
        id: country::CZ,
        name: "Czechia",
        calling_code: 420,
    },
    CountryOption {
        id: country::DE,
        name: "Germany",
        calling_code: 49,
    },
    CountryOption {
        id: country::DJ,
        name: "Djibouti",
        calling_code: 253,
    },
    CountryOption {
        id: country::DK,
        name: "Denmark",
        calling_code: 45,
    },
    CountryOption {
        id: country::DM,
        name: "Dominica",
        calling_code: 1,
    },
    CountryOption {
        id: country::DO,
        name: "Dominican Republic",
        calling_code: 1,
    },
    CountryOption {
        id: country::DZ,
        name: "Algeria",
        calling_code: 213,
    },
    CountryOption {
        id: country::EC,
        name: "Ecuador",
        calling_code: 593,
    },
    CountryOption {
        id: country::EE,
        name: "Estonia",
        calling_code: 372,
    },
    CountryOption {
        id: country::EG,
        name: "Egypt",
        calling_code: 20,
    },
    CountryOption {
        id: country::EH,
        name: "Western Sahara",
        calling_code: 212,
    },
    CountryOption {
        id: country::ER,
        name: "Eritrea",
        calling_code: 291,
    },
    CountryOption {
        id: country::ES,
        name: "Spain",
        calling_code: 34,
    },
    CountryOption {
        id: country::ET,
        name: "Ethiopia",
        calling_code: 251,
    },
    CountryOption {
        id: country::FI,
        name: "Finland",
        calling_code: 358,
    },
    CountryOption {
        id: country::FJ,
        name: "Fiji",
        calling_code: 679,
    },
    CountryOption {
        id: country::FK,
        name: "Falkland Islands (Malvinas)",
        calling_code: 500,
    },
    CountryOption {
        id: country::FM,
        name: "Micronesia, Federated States of",
        calling_code: 691,
    },
    CountryOption {
        id: country::FO,
        name: "Faroe Islands",
        calling_code: 298,
    },
    CountryOption {
        id: country::FR,
        name: "France",
        calling_code: 33,
    },
    CountryOption {
        id: country::GA,
        name: "Gabon",
        calling_code: 241,
    },
    CountryOption {
        id: country::GB,
        name: "United Kingdom",
        calling_code: 44,
    },
    CountryOption {
        id: country::GD,
        name: "Grenada",
        calling_code: 1,
    },
    CountryOption {
        id: country::GE,
        name: "Georgia",
        calling_code: 995,
    },
    CountryOption {
        id: country::GF,
        name: "French Guiana",
        calling_code: 594,
    },
    CountryOption {
        id: country::GG,
        name: "Guernsey",
        calling_code: 44,
    },
    CountryOption {
        id: country::GH,
        name: "Ghana",
        calling_code: 233,
    },
    CountryOption {
        id: country::GI,
        name: "Gibraltar",
        calling_code: 350,
    },
    CountryOption {
        id: country::GL,
        name: "Greenland",
        calling_code: 299,
    },
    CountryOption {
        id: country::GM,
        name: "Gambia",
        calling_code: 220,
    },
    CountryOption {
        id: country::GN,
        name: "Guinea",
        calling_code: 224,
    },
    CountryOption {
        id: country::GP,
        name: "Guadeloupe",
        calling_code: 590,
    },
    CountryOption {
        id: country::GQ,
        name: "Equatorial Guinea",
        calling_code: 240,
    },
    CountryOption {
        id: country::GR,
        name: "Greece",
        calling_code: 30,
    },
    CountryOption {
        id: country::GT,
        name: "Guatemala",
        calling_code: 502,
    },
    CountryOption {
        id: country::GU,
        name: "Guam",
        calling_code: 1,
    },
    CountryOption {
        id: country::GW,
        name: "Guinea-Bissau",
        calling_code: 245,
    },
    CountryOption {
        id: country::GY,
        name: "Guyana",
        calling_code: 592,
    },
    CountryOption {
        id: country::HK,
        name: "Hong Kong",
        calling_code: 852,
    },
    CountryOption {
        id: country::HN,
        name: "Honduras",
        calling_code: 504,
    },
    CountryOption {
        id: country::HR,
        name: "Croatia",
        calling_code: 385,
    },
    CountryOption {
        id: country::HT,
        name: "Haiti",
        calling_code: 509,
    },
    CountryOption {
        id: country::HU,
        name: "Hungary",
        calling_code: 36,
    },
    CountryOption {
        id: country::ID,
        name: "Indonesia",
        calling_code: 62,
    },
    CountryOption {
        id: country::IE,
        name: "Ireland",
        calling_code: 353,
    },
    CountryOption {
        id: country::IL,
        name: "Israel",
        calling_code: 972,
    },
    CountryOption {
        id: country::IM,
        name: "Isle of Man",
        calling_code: 44,
    },
    CountryOption {
        id: country::IN,
        name: "India",
        calling_code: 91,
    },
    CountryOption {
        id: country::IO,
        name: "British Indian Ocean Territory",
        calling_code: 246,
    },
    CountryOption {
        id: country::IQ,
        name: "Iraq",
        calling_code: 964,
    },
    CountryOption {
        id: country::IR,
        name: "Iran, Islamic Republic of",
        calling_code: 98,
    },
    CountryOption {
        id: country::IS,
        name: "Iceland",
        calling_code: 354,
    },
    CountryOption {
        id: country::IT,
        name: "Italy",
        calling_code: 39,
    },
    CountryOption {
        id: country::JE,
        name: "Jersey",
        calling_code: 44,
    },
    CountryOption {
        id: country::JM,
        name: "Jamaica",
        calling_code: 1,
    },
    CountryOption {
        id: country::JO,
        name: "Jordan",
        calling_code: 962,
    },
    CountryOption {
        id: country::JP,
        name: "Japan",
        calling_code: 81,
    },
    CountryOption {
        id: country::KE,
        name: "Kenya",
        calling_code: 254,
    },
    CountryOption {
        id: country::KG,
        name: "Kyrgyzstan",
        calling_code: 996,
    },
    CountryOption {
        id: country::KH,
        name: "Cambodia",
        calling_code: 855,
    },
    CountryOption {
        id: country::KI,
        name: "Kiribati",
        calling_code: 686,
    },
    CountryOption {
        id: country::KM,
        name: "Comoros",
        calling_code: 269,
    },
    CountryOption {
        id: country::KN,
        name: "Saint Kitts and Nevis",
        calling_code: 1,
    },
    CountryOption {
        id: country::KP,
        name: "Korea, Democratic People's Republic of",
        calling_code: 850,
    },
    CountryOption {
        id: country::KR,
        name: "Korea, Republic of",
        calling_code: 82,
    },
    CountryOption {
        id: country::KW,
        name: "Kuwait",
        calling_code: 965,
    },
    CountryOption {
        id: country::KY,
        name: "Cayman Islands",
        calling_code: 1,
    },
    CountryOption {
        id: country::KZ,
        name: "Kazakhstan",
        calling_code: 7,
    },
    CountryOption {
        id: country::LA,
        name: "Lao People's Democratic Republic",
        calling_code: 856,
    },
    CountryOption {
        id: country::LB,
        name: "Lebanon",
        calling_code: 961,
    },
    CountryOption {
        id: country::LC,
        name: "Saint Lucia",
        calling_code: 1,
    },
    CountryOption {
        id: country::LI,
        name: "Liechtenstein",
        calling_code: 423,
    },
    CountryOption {
        id: country::LK,
        name: "Sri Lanka",
        calling_code: 94,
    },
    CountryOption {
        id: country::LR,
        name: "Liberia",
        calling_code: 231,
    },
    CountryOption {
        id: country::LS,
        name: "Lesotho",
        calling_code: 266,
    },
    CountryOption {
        id: country::LT,
        name: "Lithuania",
        calling_code: 370,
    },
    CountryOption {
        id: country::LU,
        name: "Luxembourg",
        calling_code: 352,
    },
    CountryOption {
        id: country::LV,
        name: "Latvia",
        calling_code: 371,
    },
    CountryOption {
        id: country::LY,
        name: "Libya",
        calling_code: 218,
    },
    CountryOption {
        id: country::MA,
        name: "Morocco",
        calling_code: 212,
    },
    CountryOption {
        id: country::MC,
        name: "Monaco",
        calling_code: 377,
    },
    CountryOption {
        id: country::MD,
        name: "Moldova, Republic of",
        calling_code: 373,
    },
    CountryOption {
        id: country::ME,
        name: "Montenegro",
        calling_code: 382,
    },
    CountryOption {
        id: country::MF,
        name: "Saint Martin (French part)",
        calling_code: 590,
    },
    CountryOption {
        id: country::MG,
        name: "Madagascar",
        calling_code: 261,
    },
    CountryOption {
        id: country::MH,
        name: "Marshall Islands",
        calling_code: 692,
    },
    CountryOption {
        id: country::MK,
        name: "North Macedonia",
        calling_code: 389,
    },
    CountryOption {
        id: country::ML,
        name: "Mali",
        calling_code: 223,
    },
    CountryOption {
        id: country::MM,
        name: "Myanmar",
        calling_code: 95,
    },
    CountryOption {
        id: country::MN,
        name: "Mongolia",
        calling_code: 976,
    },
    CountryOption {
        id: country::MO,
        name: "Macao",
        calling_code: 853,
    },
    CountryOption {
        id: country::MP,
        name: "Northern Mariana Islands",
        calling_code: 1,
    },
    CountryOption {
        id: country::MQ,
        name: "Martinique",
        calling_code: 596,
    },
    CountryOption {
        id: country::MR,
        name: "Mauritania",
        calling_code: 222,
    },
    CountryOption {
        id: country::MS,
        name: "Montserrat",
        calling_code: 1,
    },
    CountryOption {
        id: country::MT,
        name: "Malta",
        calling_code: 356,
    },
    CountryOption {
        id: country::MU,
        name: "Mauritius",
        calling_code: 230,
    },
    CountryOption {
        id: country::MV,
        name: "Maldives",
        calling_code: 960,
    },
    CountryOption {
        id: country::MW,
        name: "Malawi",
        calling_code: 265,
    },
    CountryOption {
        id: country::MX,
        name: "Mexico",
        calling_code: 52,
    },
    CountryOption {
        id: country::MY,
        name: "Malaysia",
        calling_code: 60,
    },
    CountryOption {
        id: country::MZ,
        name: "Mozambique",
        calling_code: 258,
    },
    CountryOption {
        id: country::NA,
        name: "Namibia",
        calling_code: 264,
    },
    CountryOption {
        id: country::NC,
        name: "New Caledonia",
        calling_code: 687,
    },
    CountryOption {
        id: country::NE,
        name: "Niger",
        calling_code: 227,
    },
    CountryOption {
        id: country::NF,
        name: "Norfolk Island",
        calling_code: 672,
    },
    CountryOption {
        id: country::NG,
        name: "Nigeria",
        calling_code: 234,
    },
    CountryOption {
        id: country::NI,
        name: "Nicaragua",
        calling_code: 505,
    },
    CountryOption {
        id: country::NL,
        name: "Netherlands",
        calling_code: 31,
    },
    CountryOption {
        id: country::NO,
        name: "Norway",
        calling_code: 47,
    },
    CountryOption {
        id: country::NP,
        name: "Nepal",
        calling_code: 977,
    },
    CountryOption {
        id: country::NR,
        name: "Nauru",
        calling_code: 674,
    },
    CountryOption {
        id: country::NU,
        name: "Niue",
        calling_code: 683,
    },
    CountryOption {
        id: country::NZ,
        name: "New Zealand",
        calling_code: 64,
    },
    CountryOption {
        id: country::OM,
        name: "Oman",
        calling_code: 968,
    },
    CountryOption {
        id: country::PA,
        name: "Panama",
        calling_code: 507,
    },
    CountryOption {
        id: country::PE,
        name: "Peru",
        calling_code: 51,
    },
    CountryOption {
        id: country::PF,
        name: "French Polynesia",
        calling_code: 689,
    },
    CountryOption {
        id: country::PG,
        name: "Papua New Guinea",
        calling_code: 675,
    },
    CountryOption {
        id: country::PH,
        name: "Philippines",
        calling_code: 63,
    },
    CountryOption {
        id: country::PK,
        name: "Pakistan",
        calling_code: 92,
    },
    CountryOption {
        id: country::PL,
        name: "Poland",
        calling_code: 48,
    },
    CountryOption {
        id: country::PM,
        name: "Saint Pierre and Miquelon",
        calling_code: 508,
    },
    CountryOption {
        id: country::PR,
        name: "Puerto Rico",
        calling_code: 1,
    },
    CountryOption {
        id: country::PS,
        name: "Palestine, State of",
        calling_code: 970,
    },
    CountryOption {
        id: country::PT,
        name: "Portugal",
        calling_code: 351,
    },
    CountryOption {
        id: country::PW,
        name: "Palau",
        calling_code: 680,
    },
    CountryOption {
        id: country::PY,
        name: "Paraguay",
        calling_code: 595,
    },
    CountryOption {
        id: country::QA,
        name: "Qatar",
        calling_code: 974,
    },
    CountryOption {
        id: country::RE,
        name: "Réunion",
        calling_code: 262,
    },
    CountryOption {
        id: country::RO,
        name: "Romania",
        calling_code: 40,
    },
    CountryOption {
        id: country::RS,
        name: "Serbia",
        calling_code: 381,
    },
    CountryOption {
        id: country::RU,
        name: "Russian Federation",
        calling_code: 7,
    },
    CountryOption {
        id: country::RW,
        name: "Rwanda",
        calling_code: 250,
    },
    CountryOption {
        id: country::SA,
        name: "Saudi Arabia",
        calling_code: 966,
    },
    CountryOption {
        id: country::SB,
        name: "Solomon Islands",
        calling_code: 677,
    },
    CountryOption {
        id: country::SC,
        name: "Seychelles",
        calling_code: 248,
    },
    CountryOption {
        id: country::SD,
        name: "Sudan",
        calling_code: 249,
    },
    CountryOption {
        id: country::SE,
        name: "Sweden",
        calling_code: 46,
    },
    CountryOption {
        id: country::SG,
        name: "Singapore",
        calling_code: 65,
    },
    CountryOption {
        id: country::SH,
        name: "Saint Helena, Ascension and Tristan da Cunha",
        calling_code: 290,
    },
    CountryOption {
        id: country::SI,
        name: "Slovenia",
        calling_code: 386,
    },
    CountryOption {
        id: country::SJ,
        name: "Svalbard and Jan Mayen",
        calling_code: 47,
    },
    CountryOption {
        id: country::SK,
        name: "Slovakia",
        calling_code: 421,
    },
    CountryOption {
        id: country::SL,
        name: "Sierra Leone",
        calling_code: 232,
    },
    CountryOption {
        id: country::SM,
        name: "San Marino",
        calling_code: 378,
    },
    CountryOption {
        id: country::SN,
        name: "Senegal",
        calling_code: 221,
    },
    CountryOption {
        id: country::SO,
        name: "Somalia",
        calling_code: 252,
    },
    CountryOption {
        id: country::SR,
        name: "Suriname",
        calling_code: 597,
    },
    CountryOption {
        id: country::SS,
        name: "South Sudan",
        calling_code: 211,
    },
    CountryOption {
        id: country::ST,
        name: "Sao Tome and Principe",
        calling_code: 239,
    },
    CountryOption {
        id: country::SV,
        name: "El Salvador",
        calling_code: 503,
    },
    CountryOption {
        id: country::SX,
        name: "Sint Maarten (Dutch part)",
        calling_code: 1,
    },
    CountryOption {
        id: country::SY,
        name: "Syrian Arab Republic",
        calling_code: 963,
    },
    CountryOption {
        id: country::SZ,
        name: "Eswatini",
        calling_code: 268,
    },
    CountryOption {
        id: country::TA,
        name: "Tristan da Cunha",
        calling_code: 290,
    },
    CountryOption {
        id: country::TC,
        name: "Turks and Caicos Islands",
        calling_code: 1,
    },
    CountryOption {
        id: country::TD,
        name: "Chad",
        calling_code: 235,
    },
    CountryOption {
        id: country::TG,
        name: "Togo",
        calling_code: 228,
    },
    CountryOption {
        id: country::TH,
        name: "Thailand",
        calling_code: 66,
    },
    CountryOption {
        id: country::TJ,
        name: "Tajikistan",
        calling_code: 992,
    },
    CountryOption {
        id: country::TK,
        name: "Tokelau",
        calling_code: 690,
    },
    CountryOption {
        id: country::TL,
        name: "Timor-Leste",
        calling_code: 670,
    },
    CountryOption {
        id: country::TM,
        name: "Turkmenistan",
        calling_code: 993,
    },
    CountryOption {
        id: country::TN,
        name: "Tunisia",
        calling_code: 216,
    },
    CountryOption {
        id: country::TO,
        name: "Tonga",
        calling_code: 676,
    },
    CountryOption {
        id: country::TR,
        name: "Türkiye",
        calling_code: 90,
    },
    CountryOption {
        id: country::TT,
        name: "Trinidad and Tobago",
        calling_code: 1,
    },
    CountryOption {
        id: country::TV,
        name: "Tuvalu",
        calling_code: 688,
    },
    CountryOption {
        id: country::TW,
        name: "Taiwan, Province of China",
        calling_code: 886,
    },
    CountryOption {
        id: country::TZ,
        name: "Tanzania, United Republic of",
        calling_code: 255,
    },
    CountryOption {
        id: country::UA,
        name: "Ukraine",
        calling_code: 380,
    },
    CountryOption {
        id: country::UG,
        name: "Uganda",
        calling_code: 256,
    },
    CountryOption {
        id: country::US,
        name: "United States",
        calling_code: 1,
    },
    CountryOption {
        id: country::UY,
        name: "Uruguay",
        calling_code: 598,
    },
    CountryOption {
        id: country::UZ,
        name: "Uzbekistan",
        calling_code: 998,
    },
    CountryOption {
        id: country::VA,
        name: "Holy See (Vatican City State)",
        calling_code: 39,
    },
    CountryOption {
        id: country::VC,
        name: "Saint Vincent and the Grenadines",
        calling_code: 1,
    },
    CountryOption {
        id: country::VE,
        name: "Venezuela, Bolivarian Republic of",
        calling_code: 58,
    },
    CountryOption {
        id: country::VG,
        name: "Virgin Islands, British",
        calling_code: 1,
    },
    CountryOption {
        id: country::VI,
        name: "Virgin Islands, U.S.",
        calling_code: 1,
    },
    CountryOption {
        id: country::VN,
        name: "Viet Nam",
        calling_code: 84,
    },
    CountryOption {
        id: country::VU,
        name: "Vanuatu",
        calling_code: 678,
    },
    CountryOption {
        id: country::WF,
        name: "Wallis and Futuna",
        calling_code: 681,
    },
    CountryOption {
        id: country::WS,
        name: "Samoa",
        calling_code: 685,
    },
    CountryOption {
        id: country::XK,
        name: "Kosovo",
        calling_code: 383,
    },
    CountryOption {
        id: country::YE,
        name: "Yemen",
        calling_code: 967,
    },
    CountryOption {
        id: country::YT,
        name: "Mayotte",
        calling_code: 262,
    },
    CountryOption {
        id: country::ZA,
        name: "South Africa",
        calling_code: 27,
    },
    CountryOption {
        id: country::ZM,
        name: "Zambia",
        calling_code: 260,
    },
    CountryOption {
        id: country::ZW,
        name: "Zimbabwe",
        calling_code: 263,
    },
];
