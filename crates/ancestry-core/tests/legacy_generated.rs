//! Převod velkých vygenerovaných souborů Ancestry 1 (.rodz, .rodx): bez hesla,
//! s heslem (ZipCrypto i AES), poškozené soubory. Vše syntetické, vzniká v kódu.

use std::io::Write;

use ancestry_core::Store;
use ancestry_core::legacy::{self, LegacyError};
use zip::write::SimpleFileOptions;

const PEOPLE: usize = 2000;

/// XML ve formátu Ancestry 1: řetězec rodin, kde každá dvojice má tři děti.
fn sample_xml() -> String {
    let mut people = String::new();
    let mut partnerships = String::new();
    for n in 1..=PEOPLE {
        let male = n % 2 == 1;
        // rodiče: osoby n/3 páru (otec liché, matka sudé číslo)
        let parents = if n > 2 {
            let pair = (n - 3) / 3;
            let father = pair * 2 + 1;
            format!("<Father>{father}</Father><Mother>{}</Mother>", father + 1)
        } else {
            String::new()
        };
        let photos = if n % 100 == 0 {
            format!("<Photos><PhotoNumber>{}</PhotoNumber></Photos>", n / 100)
        } else {
            String::new()
        };
        people += &format!(
            "<Person><Number>{n}</Number><ID>{n}</ID><FirstName>{}</FirstName><LastName>{}</LastName>\
             <Gender>{}</Gender><Locked>false</Locked><IsLiving>{}</IsLiving>\
             <Birth><Date>{}.{}.{}</Date><Place>Obec {}</Place></Birth>\
             <Residence Primary=\"true\"><Text>Ulice {n} &amp; spol.</Text><From>1900</From></Residence>\
             <Head>false</Head>{parents}<InsertDate/><LastChange/>{photos}</Person>\n",
            if male { "Jan" } else { "Marie" },
            if male { "Novák" } else { "Nováková" },
            if male { "M" } else { "F" },
            n > PEOPLE - 50,
            1 + n % 28,
            1 + n % 12,
            1700 + n / 8,
            n % 50,
        );
        if male && n < PEOPLE {
            partnerships += &format!(
                "<Partnership><Partner1>{n}</Partner1><Partner2>{}</Partner2><Tag1>0</Tag1><Tag2>0</Tag2>\
                 <Type>1</Type><WeddingDate>1.6.{}</WeddingDate><WeddingPlace>Brno</WeddingPlace></Partnership>\n",
                n + 1,
                1720 + n / 8,
            );
        }
    }
    let photos: String = (1..=PEOPLE / 100)
        .map(|i| {
            format!(
                "<Photo><IDNumber>{i}</IDNumber><Name>Fotka {i}</Name><Year>1950</Year></Photo>"
            )
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Ancestry><Version><MajorVersion>1</MajorVersion>\
         <MinorVersion>0</MinorVersion><Release>21</Release><Build>86</Build></Version>\
         <General><Name>Vygenerovaný rodokmen</Name><ActivePerson>1</ActivePerson></General>\
         <Photos>{photos}</Photos><Documents/><Files/>\
         <Groups><Group><Name>Skupina</Name><Members><MemberNumber>1</MemberNumber><MemberNumber>2</MemberNumber></Members></Group></Groups>\
         <People>\n{people}</People><Partnerships>\n{partnerships}</Partnerships><Trees><Tree><Name>Rodiče</Name><FreeID>9</FreeID><Entities>\
         <EntityPerson X=\"0\" Y=\"0\"><ID>1</ID><Person>5</Person><Background>16777215</Background><Border>0</Border><Head>false</Head><Font/></EntityPerson>\
         <EntityPerson X=\"140\" Y=\"0\"><ID>2</ID><Person>6</Person><Background>8454143</Background><Border>32768</Border><Head>false</Head><Font><Name>Arial</Name><Charset>1</Charset><Color>255</Color><Height>-11</Height><Size>8</Size><Italic>false</Italic><Bold>true</Bold><Underline>false</Underline><StrikeOut>false</StrikeOut></Font></EntityPerson>\
         <EntityPerson X=\"70\" Y=\"90\"><ID>3</ID><Person>10</Person><Background>-16777211</Background><Border>0</Border><Head>false</Head><Font/></EntityPerson>\
         <EntityComment X=\"300\" Y=\"10\"><ID>4</ID><Lines><TextLine>první řádek</TextLine><TextLine>druhý</TextLine></Lines><Background>12632256</Background><Border>0</Border><Font/></EntityComment>\
         <EntityLine><ID>5</ID><Color>0</Color><Entity1>1</Entity1><Entity2>3</Entity2></EntityLine>\
         <EntityBrokenLine><ID>6</ID><Color>0</Color><Entity1>1</Entity1><Entity2>77</Entity2></EntityBrokenLine>\
         <EntityDoubleBrokenLine><ID>7</ID><Color>255</Color><Entity1>2</Entity1><Entity2>4</Entity2><Type>1</Type><Break>220</Break></EntityDoubleBrokenLine>\
         </Entities></Tree></Trees></Ancestry>"
    )
}

enum Crypt {
    None,
    ZipCrypto,
    Aes,
}

fn rodz(xml: &str, crypt: Crypt, password: &str) -> Vec<u8> {
    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut buf);
        let base = SimpleFileOptions::default();
        let options = match crypt {
            Crypt::None => base,
            Crypt::ZipCrypto => {
                use zip::unstable::write::FileOptionsExt;
                base.with_deprecated_encryption(password.as_bytes())
                    .unwrap()
            }
            Crypt::Aes => base.with_aes_encryption(zip::AesMode::Aes256, password),
        };
        zip.start_file("project.rodx", options).unwrap();
        zip.write_all(xml.as_bytes()).unwrap();
        for i in 1..=PEOPLE / 100 {
            zip.start_file(format!("photos/photo{i}.jpg"), options)
                .unwrap();
            zip.write_all(format!("JPEG {i}").as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    }
    buf.into_inner()
}

struct TempDir(std::path::PathBuf);
impl TempDir {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("ancestry-legacy-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
    fn file(&self, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, bytes).unwrap();
        p
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn check_import(path: &std::path::Path, password: Option<&str>, media: usize) {
    let tree = legacy::load(path, password).unwrap();
    assert_eq!(tree.people.len(), PEOPLE);
    let mut s = Store::in_memory().unwrap();
    let report = s.import_legacy(&tree).unwrap();
    assert_eq!(report.people, PEOPLE);
    assert_eq!(report.media, media);
    assert_eq!(s.stats().unwrap().people as usize, PEOPLE);
    // osoba 10 má rodiče 5 a 6, tři sourozence a fotku nemá; osoba 100 fotku má
    let list = s.person_summaries().unwrap();
    assert_eq!(list.len(), PEOPLE);
    let by_ident = |id: &str| list.iter().find(|p| p.ident == id).unwrap().id;
    let card = s.person_card(by_ident("10")).unwrap().unwrap();
    let parents = &card.parents[0];
    assert_eq!(parents.father.as_ref().unwrap().id, by_ident("5"));
    assert_eq!(parents.mother.as_ref().unwrap().id, by_ident("6"));
    assert_eq!(parents.siblings.len(), 2);
    assert_eq!(
        card.events.iter().filter(|e| e.kind == "residence").count(),
        1
    );
    let with_photo = s.person_card(by_ident("100")).unwrap().unwrap();
    assert_eq!(with_photo.media.len(), usize::from(media > 0));
    let pair = s.person_card(by_ident("9")).unwrap().unwrap();
    assert_eq!(pair.unions.len(), 1);
    assert_eq!(pair.unions[0].children.len(), 3);

    // uložené zobrazení: osoby, barvy, komentář, rozestupy podle větších boxů
    let views = s.views().unwrap();
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].name, "Rodiče");
    assert_eq!(views[0].people, 3);
    let data = s.view(views[0].id).unwrap().unwrap().data;
    let boxes = data["boxes"].as_array().unwrap();
    assert_eq!(boxes[0]["person"].as_i64(), Some(by_ident("5")));
    assert!(boxes[0].get("color").is_none(), "bílá = bez barvy");
    assert_eq!(boxes[1]["color"], "#ffff80");
    assert!(
        boxes[2].get("color").is_none(),
        "systémová barva = bez barvy"
    );
    assert!(
        boxes[1]["x"].as_f64().unwrap() >= 194.0,
        "boxy se nepřekrývají"
    );
    assert!(boxes[2]["y"].as_f64().unwrap() >= 106.0);
    assert_eq!(data["comments"][0]["text"], "první řádek\ndruhý");
    // vzhled boxu: rámeček, barva a tučné písmo; černá = výchozí
    assert_eq!(boxes[1]["border"], "#008000");
    assert_eq!(boxes[1]["ink"], "#ff0000");
    assert_eq!(boxes[1]["bold"], true);
    assert!(boxes[0].get("border").is_none() && boxes[0].get("bold").is_none());
    // ruční čáry: čára rodič – dítě a čára ke spojnici se nepřebírají (kreslí se samy)
    let lines = data["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0]["from"], boxes[1]["key"]);
    assert_eq!(lines[0]["to"], data["comments"][0]["key"]);
    assert_eq!(lines[0]["shape"], "hv");
    assert_eq!(lines[0]["color"], "#ff0000");
    let (x1, x2) = (
        boxes[1]["x"].as_f64().unwrap(),
        data["comments"][0]["x"].as_f64().unwrap(),
    );
    let at = lines[0]["at"].as_f64().unwrap();
    assert!(
        at > x1 && at < x2 + 176.0,
        "zlom mezi konci: {x1} {at} {x2}"
    );
    let graph = s
        .view_graph(
            &boxes
                .iter()
                .map(|b| b["person"].as_i64().unwrap())
                .collect::<Vec<_>>(),
        )
        .unwrap();
    assert_eq!(graph.families.len(), 1);
}

#[test]
fn large_rodz_rodx_and_passwords() {
    let xml = sample_xml();
    let dir = TempDir::new("ok");

    check_import(
        &dir.file("velky.rodz", &rodz(&xml, Crypt::None, "")),
        None,
        PEOPLE / 100,
    );
    check_import(&dir.file("velky.rodx", xml.as_bytes()), None, 0);

    for (name, crypt) in [("zipcrypto", Crypt::ZipCrypto), ("aes", Crypt::Aes)] {
        let path = dir.file(&format!("{name}.rodz"), &rodz(&xml, crypt, "tajné heslo"));
        check_import(&path, Some("tajné heslo"), PEOPLE / 100);
        assert!(
            matches!(
                legacy::load(&path, None),
                Err(LegacyError::PasswordRequired)
            ),
            "{name}: bez hesla"
        );
        assert!(
            matches!(
                legacy::load(&path, Some("špatně")),
                Err(LegacyError::WrongPassword)
            ),
            "{name}: špatné heslo"
        );
    }
}

#[test]
fn damaged_files_fail_cleanly() {
    let xml = sample_xml();
    let dir = TempDir::new("bad");
    let good = rodz(&xml, Crypt::None, "");
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("prazdny.rodz", Vec::new()),
        (
            "nahodny.rodz",
            (0..5000u32)
                .map(|i| (i.wrapping_mul(2654435761) >> 13) as u8)
                .collect(),
        ),
        ("useknuty.rodz", good[..good.len() / 2].to_vec()),
        ("useknuty.rodx", xml.as_bytes()[..xml.len() / 2].to_vec()),
        ("bez-xml.rodz", {
            let mut buf = std::io::Cursor::new(Vec::new());
            let mut zip = zip::ZipWriter::new(&mut buf);
            zip.start_file("photos/photo1.jpg", SimpleFileOptions::default())
                .unwrap();
            zip.write_all(b"x").unwrap();
            zip.finish().unwrap();
            buf.into_inner()
        }),
    ];
    for (name, bytes) in cases {
        let path = dir.file(name, &bytes);
        let result = std::panic::catch_unwind(|| legacy::load(&path, None));
        match result {
            Ok(Err(_)) => {}
            Ok(Ok(tree)) => {
                // tolerantní čtení smí vrátit část dat, ale převod nesmí spadnout
                let mut s = Store::in_memory().unwrap();
                s.import_legacy(&tree).unwrap();
            }
            Err(_) => panic!("{name}: čtení spadlo"),
        }
    }
}
