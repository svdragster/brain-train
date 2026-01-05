//! Capital city data for geography quizzes

use std::collections::HashMap;
use std::sync::LazyLock;

/// Mapping of ISO alpha-3 country codes to capital cities
pub static CAPITALS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    let mut map = HashMap::new();

    // Africa
    map.insert("DZA", "Algiers");
    map.insert("AGO", "Luanda");
    map.insert("BEN", "Porto-Novo");
    map.insert("BWA", "Gaborone");
    map.insert("BFA", "Ouagadougou");
    map.insert("BDI", "Gitega");
    map.insert("CPV", "Praia");
    map.insert("CMR", "Yaoundé");
    map.insert("CAF", "Bangui");
    map.insert("TCD", "N'Djamena");
    map.insert("COM", "Moroni");
    map.insert("COG", "Brazzaville");
    map.insert("COD", "Kinshasa");
    map.insert("CIV", "Yamoussoukro");
    map.insert("DJI", "Djibouti");
    map.insert("EGY", "Cairo");
    map.insert("GNQ", "Malabo");
    map.insert("ERI", "Asmara");
    map.insert("SWZ", "Mbabane");
    map.insert("ETH", "Addis Ababa");
    map.insert("GAB", "Libreville");
    map.insert("GMB", "Banjul");
    map.insert("GHA", "Accra");
    map.insert("GIN", "Conakry");
    map.insert("GNB", "Bissau");
    map.insert("KEN", "Nairobi");
    map.insert("LSO", "Maseru");
    map.insert("LBR", "Monrovia");
    map.insert("LBY", "Tripoli");
    map.insert("MDG", "Antananarivo");
    map.insert("MWI", "Lilongwe");
    map.insert("MLI", "Bamako");
    map.insert("MRT", "Nouakchott");
    map.insert("MUS", "Port Louis");
    map.insert("MAR", "Rabat");
    map.insert("MOZ", "Maputo");
    map.insert("NAM", "Windhoek");
    map.insert("NER", "Niamey");
    map.insert("NGA", "Abuja");
    map.insert("RWA", "Kigali");
    map.insert("STP", "São Tomé");
    map.insert("SEN", "Dakar");
    map.insert("SYC", "Victoria");
    map.insert("SLE", "Freetown");
    map.insert("SOM", "Mogadishu");
    map.insert("ZAF", "Pretoria");
    map.insert("SSD", "Juba");
    map.insert("SDN", "Khartoum");
    map.insert("TZA", "Dodoma");
    map.insert("TGO", "Lomé");
    map.insert("TUN", "Tunis");
    map.insert("UGA", "Kampala");
    map.insert("ZMB", "Lusaka");
    map.insert("ZWE", "Harare");

    // Asia
    map.insert("AFG", "Kabul");
    map.insert("ARM", "Yerevan");
    map.insert("AZE", "Baku");
    map.insert("BHR", "Manama");
    map.insert("BGD", "Dhaka");
    map.insert("BTN", "Thimphu");
    map.insert("BRN", "Bandar Seri Begawan");
    map.insert("KHM", "Phnom Penh");
    map.insert("CHN", "Beijing");
    map.insert("CYP", "Nicosia");
    map.insert("GEO", "Tbilisi");
    map.insert("IND", "New Delhi");
    map.insert("IDN", "Jakarta");
    map.insert("IRN", "Tehran");
    map.insert("IRQ", "Baghdad");
    map.insert("ISR", "Jerusalem");
    map.insert("JPN", "Tokyo");
    map.insert("JOR", "Amman");
    map.insert("KAZ", "Astana");
    map.insert("KWT", "Kuwait City");
    map.insert("KGZ", "Bishkek");
    map.insert("LAO", "Vientiane");
    map.insert("LBN", "Beirut");
    map.insert("MYS", "Kuala Lumpur");
    map.insert("MDV", "Malé");
    map.insert("MNG", "Ulaanbaatar");
    map.insert("MMR", "Naypyidaw");
    map.insert("NPL", "Kathmandu");
    map.insert("PRK", "Pyongyang");
    map.insert("OMN", "Muscat");
    map.insert("PAK", "Islamabad");
    map.insert("PSE", "Ramallah");
    map.insert("PHL", "Manila");
    map.insert("QAT", "Doha");
    map.insert("SAU", "Riyadh");
    map.insert("SGP", "Singapore");
    map.insert("KOR", "Seoul");
    map.insert("LKA", "Sri Jayawardenepura Kotte");
    map.insert("SYR", "Damascus");
    map.insert("TWN", "Taipei");
    map.insert("TJK", "Dushanbe");
    map.insert("THA", "Bangkok");
    map.insert("TLS", "Dili");
    map.insert("TUR", "Ankara");
    map.insert("TKM", "Ashgabat");
    map.insert("ARE", "Abu Dhabi");
    map.insert("UZB", "Tashkent");
    map.insert("VNM", "Hanoi");
    map.insert("YEM", "Sana'a");

    // Europe
    map.insert("ALB", "Tirana");
    map.insert("AND", "Andorra la Vella");
    map.insert("AUT", "Vienna");
    map.insert("BLR", "Minsk");
    map.insert("BEL", "Brussels");
    map.insert("BIH", "Sarajevo");
    map.insert("BGR", "Sofia");
    map.insert("HRV", "Zagreb");
    map.insert("CZE", "Prague");
    map.insert("DNK", "Copenhagen");
    map.insert("EST", "Tallinn");
    map.insert("FIN", "Helsinki");
    map.insert("FRA", "Paris");
    map.insert("DEU", "Berlin");
    map.insert("GRC", "Athens");
    map.insert("HUN", "Budapest");
    map.insert("ISL", "Reykjavik");
    map.insert("IRL", "Dublin");
    map.insert("ITA", "Rome");
    map.insert("XKX", "Pristina");
    map.insert("KOS", "Pristina");
    map.insert("LVA", "Riga");
    map.insert("LIE", "Vaduz");
    map.insert("LTU", "Vilnius");
    map.insert("LUX", "Luxembourg");
    map.insert("MKD", "Skopje");
    map.insert("MLT", "Valletta");
    map.insert("MDA", "Chișinău");
    map.insert("MCO", "Monaco");
    map.insert("MNE", "Podgorica");
    map.insert("NLD", "Amsterdam");
    map.insert("NOR", "Oslo");
    map.insert("POL", "Warsaw");
    map.insert("PRT", "Lisbon");
    map.insert("ROU", "Bucharest");
    map.insert("RUS", "Moscow");
    map.insert("SMR", "San Marino");
    map.insert("SRB", "Belgrade");
    map.insert("SVK", "Bratislava");
    map.insert("SVN", "Ljubljana");
    map.insert("ESP", "Madrid");
    map.insert("SWE", "Stockholm");
    map.insert("CHE", "Bern");
    map.insert("UKR", "Kyiv");
    map.insert("GBR", "London");
    map.insert("VAT", "Vatican City");

    // North America
    map.insert("ATG", "St. John's");
    map.insert("BHS", "Nassau");
    map.insert("BRB", "Bridgetown");
    map.insert("BLZ", "Belmopan");
    map.insert("CAN", "Ottawa");
    map.insert("CRI", "San José");
    map.insert("CUB", "Havana");
    map.insert("DMA", "Roseau");
    map.insert("DOM", "Santo Domingo");
    map.insert("SLV", "San Salvador");
    map.insert("GRD", "St. George's");
    map.insert("GTM", "Guatemala City");
    map.insert("HTI", "Port-au-Prince");
    map.insert("HND", "Tegucigalpa");
    map.insert("JAM", "Kingston");
    map.insert("MEX", "Mexico City");
    map.insert("NIC", "Managua");
    map.insert("PAN", "Panama City");
    map.insert("KNA", "Basseterre");
    map.insert("LCA", "Castries");
    map.insert("VCT", "Kingstown");
    map.insert("TTO", "Port of Spain");
    map.insert("USA", "Washington, D.C.");

    // South America
    map.insert("ARG", "Buenos Aires");
    map.insert("BOL", "Sucre");
    map.insert("BRA", "Brasília");
    map.insert("CHL", "Santiago");
    map.insert("COL", "Bogotá");
    map.insert("ECU", "Quito");
    map.insert("GUY", "Georgetown");
    map.insert("PRY", "Asunción");
    map.insert("PER", "Lima");
    map.insert("SUR", "Paramaribo");
    map.insert("URY", "Montevideo");
    map.insert("VEN", "Caracas");

    // Oceania
    map.insert("AUS", "Canberra");
    map.insert("FJI", "Suva");
    map.insert("KIR", "Tarawa");
    map.insert("MHL", "Majuro");
    map.insert("FSM", "Palikir");
    map.insert("NRU", "Yaren");
    map.insert("NZL", "Wellington");
    map.insert("PLW", "Ngerulmud");
    map.insert("PNG", "Port Moresby");
    map.insert("WSM", "Apia");
    map.insert("SLB", "Honiara");
    map.insert("TON", "Nuku'alofa");
    map.insert("TUV", "Funafuti");
    map.insert("VUT", "Port Vila");

    map
});

/// Get the capital of a country by its ISO alpha-3 code
pub fn get_capital(iso_a3: &str) -> Option<&'static str> {
    CAPITALS.get(iso_a3).copied()
}

/// Get all capitals as a vector (useful for generating wrong answers)
pub fn all_capitals() -> Vec<&'static str> {
    CAPITALS.values().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capitals_loaded() {
        assert!(CAPITALS.len() > 150, "Should have at least 150 capitals");
    }

    #[test]
    fn test_get_capital() {
        assert_eq!(get_capital("USA"), Some("Washington, D.C."));
        assert_eq!(get_capital("DEU"), Some("Berlin"));
        assert_eq!(get_capital("JPN"), Some("Tokyo"));
        assert_eq!(get_capital("FRA"), Some("Paris"));
        assert_eq!(get_capital("INVALID"), None);
    }
}
