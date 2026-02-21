use std::collections::HashMap;

use handlebars::{Handlebars, HelperDef, handlebars_helper};
use serde::Serialize;
use serde_json::json;

fn main() {
    println!("Hello, world!");
}

#[test]
fn test_handlebars() {
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_string("hello", "Hello, {{name}}")
        .unwrap();
    handlebars
        .register_template_string("bye", "Bye, {{name}}")
        .unwrap();

    let mut data = HashMap::new();
    data.insert("name", "Ibrohim");

    let render = handlebars.render("hello", &data).unwrap();
    assert_eq!(render, "Hello, Ibrohim");

    let render = handlebars.render("bye", &data).unwrap();
    assert_eq!(render, "Bye, Ibrohim")
}

#[test]
fn test_nested_variable() {
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_string("hello", "Hello, {{person.first_name}} {{person.last_name}}")
        .unwrap();

    let mut data = HashMap::new();

    let mut person = HashMap::new();
    person.insert("first_name", "Ibrohim");
    person.insert("last_name", "Sairony");

    data.insert("person", person);

    let rendered = handlebars.render("hello", &data).unwrap();
    assert_eq!(rendered, "Hello, Ibrohim Sairony");
}

#[test]
fn test_html_escape() {
    // ! Bahaya. Jadi celah keamanan
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_string("hello", "Hello, {{{name}}}")
        .unwrap();

    let mut data = HashMap::new();
    data.insert("name", "<p>Ibrohim</p>");

    let render = handlebars.render("hello", &data).unwrap();
    assert_eq!(render, "Hello, <p>Ibrohim</p>");
}

#[test]
fn test_template_file() {
    // ! Bahaya. Jadi celah keamanan
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_file("hello", "templates/hello.mustache")
        .unwrap();

    let mut data = HashMap::new();
    data.insert("name", "Ibrohim");

    let render = handlebars.render("hello", &data).unwrap();
    assert_eq!(render, "Hello, Ibrohim");
}

#[test]
fn test_with() {
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_file("hello", "templates/with-hello.mustache")
        .unwrap();

    let mut data = HashMap::new();

    let mut person = HashMap::new();
    person.insert("first_name", "Ibrohim");
    person.insert("last_name", "Sairony");

    data.insert("person", person);

    let rendered = handlebars.render("hello", &data).unwrap();
    assert_eq!(rendered.contains("Hello Ibrohim Sairony"), true);
}

#[derive(Serialize)]
struct Data {
    person: Person,
}

#[derive(Serialize)]
struct Address {
    streat: String,
    city: String,
}
#[derive(Serialize)]
struct Person {
    first_name: String,
    last_name: String,
    hobbies: Vec<String>,
    addresses: Vec<Address>,
}

#[test]
fn test_serde() {
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_file("hello", "templates/with-hello.mustache")
        .unwrap();

    let data = Data {
        person: Person {
            first_name: "Ibrohim".to_string(),
            last_name: "Sairony".to_string(),
            hobbies: vec![],
            addresses: vec![],
        },
    };

    let rendered = handlebars.render("hello", &data).unwrap();
    assert_eq!(rendered.contains("Hello Ibrohim Sairony"), true);
}

#[test]
fn test_serde_json() {
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_file("hello", "templates/with-hello.mustache")
        .unwrap();

    let data = json!({
        "person" :  {
            "first_name" : "Ibrohim",
            "last_name" : "Sairony"
        }
    });

    let rendered = handlebars.render("hello", &data).unwrap();
    assert_eq!(rendered.contains("Hello Ibrohim Sairony"), true);
}

#[test]
fn test_if() {
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_file("layout/header", "templates/layout/header.mustache")
        .unwrap();
    handlebars
        .register_template_file("layout/footer", "templates/layout/footer.mustache")
        .unwrap();
    handlebars
        .register_template_file("blog", "templates/blog.mustache")
        .unwrap();

    let data = json!({
        "title": "belajar rust",
        "content" : "belajar rust dengan baik",
        "footer" : "Ibrohim"
    });

    let rendered = handlebars.render("blog", &data).unwrap();
    println!("{}", rendered);
    assert_eq!(rendered.contains("belajar rust"), true);
    assert_eq!(rendered.contains("belajar rust dengan baik"), true);
    assert_eq!(rendered.contains("Ibrohim"), true);
}

#[test]
fn test_if_2() {
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_file("blog", "templates/blog.mustache")
        .unwrap();

    let data = json!({
        "title": "belajar rust",
        "content" : "belajar rust dengan baik",
        "author" : "Ibrohim"
    });

    let rendered = handlebars.render("blog", &data).unwrap();
    assert_eq!(rendered.contains("belajar rust"), true);
    assert_eq!(rendered.contains("belajar rust dengan baik"), true);
    assert_eq!(rendered.contains("Annonymus"), false);
    assert_eq!(rendered.contains("Ibrohim"), true);
}

#[test]
fn test_unless() {
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_file("footer", "templates/footer.mustache")
        .unwrap();

    let data = json!({});

    let rendered = handlebars.render("footer", &data).unwrap();
    assert_eq!(
        rendered.contains("This content does not constaint footer"),
        true
    );
}

#[test]
fn test_unless_2() {
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_file("footer", "templates/footer.mustache")
        .unwrap();

    let data = json!({
        "footer" : "Ibrohim"
    });

    let rendered = handlebars.render("footer", &data).unwrap();
    assert_eq!(
        rendered.contains("This content does not constaint footer"),
        false
    );
}

#[test]
fn test_each() {
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_file("person", "templates/person.mustache")
        .unwrap();

    let data = Person {
        first_name: "Ibrohim".to_string(),
        last_name: "Sairony".to_string(),
        hobbies: vec!["Coding".to_string(), "Swimming".to_string()],
        addresses: vec![],
    };

    let rendered = handlebars.render("person", &data).unwrap();
    assert_eq!(rendered.contains("Ibrohim"), true);
    assert_eq!(rendered.contains("Sairony"), true);
    assert_eq!(rendered.contains("0 - Coding"), true);
    assert_eq!(rendered.contains("1 - Swimming"), true);
}

#[test]
fn test_each_object() {
    let mut handlebars = Handlebars::new();

    handlebars
        .register_template_file("person", "templates/person.mustache")
        .unwrap();

    let data = Person {
        first_name: "Ibrohim".to_string(),
        last_name: "Sairony".to_string(),
        hobbies: vec!["Coding".to_string(), "Swimming".to_string()],
        addresses: vec![
            Address {
                city: "Madiun".to_string(),
                streat: "Dungus".to_string(),
            },
            Address {
                city: "Ponorogo".to_string(),
                streat: "Jabung".to_string(),
            },
        ],
    };

    let rendered = handlebars.render("person", &data).unwrap();
    println!("{}", rendered);
    assert_eq!(rendered.contains("Ibrohim"), true);
    assert_eq!(rendered.contains("Sairony"), true);
    assert_eq!(rendered.contains("0 - Coding"), true);
    assert_eq!(rendered.contains("1 - Swimming"), true);
    assert_eq!(rendered.contains("city - Madiun"), true);
    assert_eq!(rendered.contains("streat - Dungus"), true);
    assert_eq!(rendered.contains("city - Ponorogo"), true);
    assert_eq!(rendered.contains("streat - Jabung"), true);
}

// Custom helper
struct DoubleNumber;
impl HelperDef for DoubleNumber {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &handlebars::Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        _ctx: &'rc handlebars::Context,
        _rc: &mut handlebars::RenderContext<'reg, 'rc>,
        out: &mut dyn handlebars::Output,
    ) -> handlebars::HelperResult {
        let param = h.param(0).unwrap().value().as_i64().unwrap();
        let double = param * 2;
        out.write(&format!("{}", double))?;
        Ok(())
    }
}

#[test]
fn test_helper() {
    let mut handlebars = Handlebars::new();
    handlebars.register_helper("double", Box::new(DoubleNumber));
    handlebars
        .register_template_string("double", "Double of {{number}} is {{double number}}")
        .unwrap();

    let data = json!({
        "number": 5
    });
    let rendered = handlebars.render("double", &data).unwrap();
    assert_eq!(rendered, "Double of 5 is 10");
}

handlebars_helper!(uppercase: |s: str| s.to_uppercase());

#[test]
fn test_helper_macro() {
    let mut handlebars = Handlebars::new();
    handlebars.register_helper("uppercase", Box::new(uppercase));
    handlebars
        .register_template_string("uppercase", "Hello, {{uppercase name}}")
        .unwrap();

    let data = json!({
        "name": "ibrohim"
    });
    let rendered = handlebars.render("uppercase", &data).unwrap();
    assert_eq!(rendered, "Hello, IBROHIM");
}
