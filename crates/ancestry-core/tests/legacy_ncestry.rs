//! Soubory `.rodz` z neoficiálního programu Ncestry Portable (syntetická data).
//!
//! Ncestry ukládá stejný soubor jako Ancestry 1, ale přidává souřadnice GPS,
//! vlastní tvar fotek a dokumentů, portrét v `<PhotoFile>`, pohlaví slovy
//! a logické hodnoty `True` / `False`.

use std::io::Write;

use ancestry_core::import_legacy_file;

const XML: &str = r#"<?xml version='1.0' encoding='utf-8'?>
<Ancestry>
  <Version><MajorVersion>1</MajorVersion><MinorVersion>0</MinorVersion><Release>21</Release><Build>86</Build></Version>
  <General><Name>Zkušební rod</Name><ActivePerson>1</ActivePerson></General>
  <Photos>
    <Photo><IDNumber>0</IDNumber><Name>Stará fotka</Name></Photo>
    <Photo><PersonID>2</PersonID><Title>Svatební</Title><FileName>svatba.png</FileName><ArchivePath>photos/2_svatba.png</ArchivePath><Primary>False</Primary><Comment><TextLine>první řádek</TextLine><TextLine>druhý</TextLine></Comment></Photo>
    <Photo><Primary>False</Primary></Photo>
  </Photos>
  <Documents>
    <Document><PersonID>1</PersonID><Title>Křestní list</Title><FileName>list.pdf</FileName><ArchivePath>documents/1_list.pdf</ArchivePath><Primary>False</Primary></Document>
  </Documents>
  <Files/><Groups/>
  <People>
    <Person><Number>1</Number><ID>1</ID><FirstName>Jan</FirstName><LastName>Dvořák</LastName><Gender>muž</Gender><Locked>False</Locked><IsLiving>False</IsLiving>
      <Birth><Date>1.2.1880</Date><Place>Lhota</Place><GPS>49.75, 15.5</GPS></Birth>
      <Death><Date>3.4.1950</Date><Place>Brno</Place><GPS>49.1951, 16.6068</GPS><BurialPlace>Brno</BurialPlace><BurialGPS>49.2, 16.6</BurialGPS></Death>
      <Head>False</Head>
      <Residence Primary="False"><Text>Lhota 12</Text><From>1880</From><To>1900</To><GPS>49.751, 15.501</GPS></Residence>
      <PhotoFile>portraits/person_1_jan.png</PhotoFile>
    </Person>
    <Person><Number>2</Number><ID>2</ID><FirstName>Marie</FirstName><LastName>Dvořáková</LastName><BirthName>Malá</BirthName><Gender>žena</Gender><Locked>True</Locked><IsLiving>True</IsLiving>
      <Birth><Date>5.6.1885</Date><Place>Lhota</Place><GPS>50.0, 14.0</GPS></Birth>
      <Head>False</Head>
    </Person>
    <Person><Number>3</Number><ID>3</ID><FirstName>Eva</FirstName><LastName>Nová</LastName><Gender>žena</Gender><Locked>False</Locked><IsLiving>False</IsLiving><Head>False</Head></Person>
  </People>
  <Partnerships>
    <Partnership><Partner1>1</Partner1><Partner2>2</Partner2><Tag1>0</Tag1><Tag2>0</Tag2><Type>1</Type><Married>True</Married><Divorced>False</Divorced><WeddingDate>7.8.1905</WeddingDate><WeddingPlace>Lhota</WeddingPlace><WeddingGPS>49.75, 15.5</WeddingGPS></Partnership>
    <Partnership><Partner1>1</Partner1><Partner2>3</Partner2><Tag1>1</Tag1><Tag2>0</Tag2><Type>1</Type><Married>False</Married><Divorced>False</Divorced></Partnership>
  </Partnerships>
  <Trees/>
</Ancestry>"#;

fn write_rodz(path: &std::path::Path) {
    let file = std::fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("project.rodx", options).unwrap();
    zip.write_all(XML.as_bytes()).unwrap();
    for (name, data) in [
        ("photos/photo0.jpg", &b"JPEG"[..]),
        ("photos/2_svatba.png", &b"\x89PNG svatba"[..]),
        ("documents/1_list.pdf", &b"%PDF list"[..]),
        ("portraits/person_1_jan.png", &b"\x89PNG jan"[..]),
    ] {
        zip.start_file(name, options).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn imports_ncestry_extensions() {
    let dir = std::env::temp_dir().join(format!("ancestry-ncestry-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ncestry.rodz");
    write_rodz(&path);
    let (store, report) = import_legacy_file(&path, None).unwrap();
    assert_eq!(report.people, 3);

    // pohlaví slovy a logické hodnoty True/False
    let people = store.person_summaries().unwrap();
    let id = |given: &str| people.iter().find(|p| p.given == given).unwrap().id;
    let jan = store.person_card(id("Jan")).unwrap().unwrap();
    let marie = store.person_card(id("Marie")).unwrap().unwrap();
    assert_eq!(format!("{:?}", jan.person.sex), "Male");
    assert_eq!(format!("{:?}", marie.person.sex), "Female");
    assert!(marie.locked && marie.person.living);
    assert!(!jan.locked && !jan.person.living);

    // souřadnice míst: první platí, rozpor se ohlásí
    let coords = store.place_coordinates().unwrap();
    assert_eq!(coords.get("Lhota"), Some(&(49.75, 15.5)));
    assert_eq!(coords.get("Brno"), Some(&(49.1951, 16.6068)));
    assert_eq!(coords.get("Lhota 12"), Some(&(49.751, 15.501)));
    let conflicts: Vec<_> = report
        .warnings
        .iter()
        .filter(|w| w.contains("Lhota") && w.contains("souřadnice"))
        .collect();
    assert_eq!(conflicts.len(), 1, "{:?}", report.warnings);
    assert!(
        report.warnings.iter().all(|w| w.contains("souřadnice")),
        "{:?}",
        report.warnings
    );

    // fotky a dokumenty ve tvaru Ncestry
    let photo = jan.media.iter().find(|m| m.kind == "document").unwrap();
    assert_eq!(photo.title, "Křestní list");
    assert!(photo.has_data);
    let wedding = marie.media.iter().find(|m| m.kind == "photo").unwrap();
    assert_eq!(wedding.title, "Svatební");
    assert_eq!(wedding.file_type, "png");
    assert_eq!(wedding.comment, "první řádek\ndruhý");
    assert!(jan.media.iter().all(|m| m.kind != "photo"));

    // portrét z <PhotoFile>
    let portrait = jan.person.portrait.expect("portrét");
    let content = store.media_content(portrait).unwrap().unwrap();
    assert_eq!(content.file_type, "png");
    assert_eq!(content.data, b"\x89PNG jan");

    // <Married>/<Divorced> mají přednost před <Type>
    let kinds: Vec<_> = jan.unions.iter().map(|u| u.kind.as_str()).collect();
    assert_eq!(kinds, vec!["married", "partners"]);

    std::fs::remove_dir_all(&dir).ok();
}
