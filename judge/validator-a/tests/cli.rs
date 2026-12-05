//! Contrato de invocación, salida y códigos de salida (FORMATO.md §5.1 y §5.5).

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_validator-a");

fn ejemplo(nombre: &str) -> String {
    format!("{}/tests/ejemplos/{nombre}", env!("CARGO_MANIFEST_DIR"))
}

fn tmp(nombre: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cli");
    fs::create_dir_all(&d).unwrap();
    d.join(nombre)
}

fn correr(args: &[&str]) -> (String, i32) {
    let Output { stdout, status, .. } = Command::new(BIN).args(args).output().unwrap();
    (String::from_utf8(stdout).unwrap(), status.code().unwrap())
}

#[test]
fn todos_validos_codigo_0() {
    let (out, code) = correr(&[
        &ejemplo("pedido-libre.json"),
        &ejemplo("solucion-libre.json"),
        &ejemplo("pedido-g2.json"),
        &ejemplo("solucion-g2.json"),
    ]);
    assert_eq!(
        out,
        "VALID solucion-libre\nVALID solucion-g2\nRESUMEN validas=2 invalidas=0\n"
    );
    assert_eq!(code, 0);
}

#[test]
fn alguno_invalido_codigo_1_y_archivo_ilegible_es_f() {
    let no_existe = tmp("no-existe.json");
    let (out, code) = correr(&[
        &ejemplo("pedido-libre.json"),
        no_existe.to_str().unwrap(),
        &ejemplo("pedido-g2.json"),
        &ejemplo("solucion-g2.json"),
    ]);
    let lineas: Vec<&str> = out.lines().collect();
    assert_eq!(lineas.len(), 3);
    assert!(lineas[0].starts_with("ERROR no-existe F "), "{}", lineas[0]);
    assert_eq!(lineas[1], "VALID solucion-g2");
    assert_eq!(lineas[2], "RESUMEN validas=1 invalidas=1");
    assert_eq!(code, 1);
}

#[test]
fn pedido_ilegible_es_f() {
    let (out, code) = correr(&["/no/existe/pedido.json", &ejemplo("solucion-libre.json")]);
    assert!(out.starts_with("ERROR solucion-libre F "), "{out}");
    assert_eq!(code, 1);
}

#[test]
fn nombre_del_caso() {
    let s = tmp("caso.txt");
    fs::write(&s, "{").unwrap();
    let (out, _) = correr(&[&ejemplo("pedido-libre.json"), s.to_str().unwrap()]);
    assert!(out.starts_with("ERROR caso.txt F "), "{out}");
    // El motivo ocupa una sola línea.
    assert_eq!(out.lines().count(), 2);
}

#[test]
fn lista() {
    let l = tmp("lista.tsv");
    fs::write(
        &l,
        format!(
            "{}\t{}\n\n{}\t{}\n",
            ejemplo("pedido-libre.json"),
            ejemplo("solucion-libre.json"),
            ejemplo("pedido-g2.json"),
            ejemplo("solucion-g2.json")
        ),
    )
    .unwrap();
    let (out, code) = correr(&["--lista", l.to_str().unwrap()]);
    assert_eq!(
        out,
        "VALID solucion-libre\nVALID solucion-g2\nRESUMEN validas=2 invalidas=0\n"
    );
    assert_eq!(code, 0);
}

/// FORMATO.md §5.1: solo se quita un sufijo final `.json` exacto, en minúsculas.
#[test]
fn nombre_del_caso_solo_quita_json_en_minusculas() {
    for (archivo, caso) in [
        ("mayus.JSON", "mayus.JSON"),
        ("doble.json.json", "doble.json"),
        ("medio.json.txt", "medio.json.txt"),
    ] {
        let s = tmp(archivo);
        fs::write(&s, "{").unwrap();
        let (out, _) = correr(&[&ejemplo("pedido-libre.json"), s.to_str().unwrap()]);
        assert!(out.starts_with(&format!("ERROR {caso} F ")), "{out}");
    }
}

/// FORMATO.md §5.1: la lista se divide por LF; un CR en cualquier parte es error de uso.
#[test]
fn lista_con_cr_es_error_de_uso() {
    let par = format!(
        "{}\t{}",
        ejemplo("pedido-libre.json"),
        ejemplo("solucion-libre.json")
    );
    for (nombre, contenido) in [
        ("crlf.tsv", format!("{par}\r\n")),
        ("cr-final.tsv", format!("{par}\n\r")),
        ("cr-medio.tsv", format!("{par}\n{par}\r{par}\n")),
    ] {
        let l = tmp(nombre);
        fs::write(&l, contenido).unwrap();
        let (out, code) = correr(&["--lista", l.to_str().unwrap()]);
        assert_eq!((out.as_str(), code), ("", 2), "{nombre}");
    }
}

/// FORMATO.md §5.5: cada error de uso da código 2, mensaje en stderr y ninguna línea de
/// caso ni `RESUMEN` en stdout.
#[test]
fn errores_de_uso_codigo_2() {
    let pedido = ejemplo("pedido-libre.json");
    let solucion = ejemplo("solucion-libre.json");
    let lista = |nombre: &str, contenido: &[u8]| {
        let l = tmp(nombre);
        fs::write(&l, contenido).unwrap();
        l.to_str().unwrap().to_owned()
    };
    let sin_tab = lista("mala.tsv", b"solo-una-ruta\n");
    let dos_tabs = lista(
        "dos-tabs.tsv",
        format!("{pedido}\t{solucion}\tx\n").as_bytes(),
    );
    let pedido_vacio = lista("pedido-vacio.tsv", format!("\t{solucion}\n").as_bytes());
    let solucion_vacia = lista("solucion-vacia.tsv", format!("{pedido}\t\n").as_bytes());
    let no_utf8 = lista("no-utf8.tsv", b"\xff\t\xfe\n");
    let cr = lista("cr.tsv", format!("{pedido}\t{solucion}\r\n").as_bytes());
    for args in [
        vec![],
        vec![pedido.as_str()],
        vec![pedido.as_str(), pedido.as_str(), pedido.as_str()],
        vec!["--lista"],
        vec!["--lista", sin_tab.as_str(), "extra"],
        vec!["--lista", "/no/existe/lista.tsv"],
        vec!["--lista", no_utf8.as_str()],
        vec!["--lista", sin_tab.as_str()],
        vec!["--lista", dos_tabs.as_str()],
        vec!["--lista", pedido_vacio.as_str()],
        vec!["--lista", solucion_vacia.as_str()],
        vec!["--lista", cr.as_str()],
    ] {
        let Output {
            stdout,
            stderr,
            status,
        } = Command::new(BIN).args(&args).output().unwrap();
        assert_eq!(status.code(), Some(2), "{args:?}");
        assert!(stdout.is_empty(), "{args:?}");
        assert!(!stderr.is_empty(), "{args:?}");
    }
}

#[track_caller]
fn error_de_uso<I, S>(args: I)
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    let args: Vec<OsString> = args.into_iter().map(|a| a.as_ref().to_owned()).collect();
    let Output {
        stdout,
        stderr,
        status,
    } = Command::new(BIN).args(&args).output().unwrap();
    assert_eq!(status.code(), Some(2), "{args:?}");
    assert!(stdout.is_empty(), "{args:?}");
    assert!(!stderr.is_empty(), "{args:?}");
}

/// FORMATO.md §5.5: ningún caso y argumentos que empiezan por `--` (salvo `--lista` como
/// primer argumento) son errores de uso.
#[test]
fn errores_de_uso_sin_casos_y_argumentos_con_guiones() {
    let pedido = ejemplo("pedido-libre.json");
    let solucion = ejemplo("solucion-libre.json");
    let vacia = tmp("sin-casos.tsv");
    fs::write(&vacia, "").unwrap();
    let solo_lf = tmp("solo-lf.tsv");
    fs::write(&solo_lf, "\n\n").unwrap();
    let vacia = vacia.to_str().unwrap();
    let solo_lf = solo_lf.to_str().unwrap();
    for args in [
        vec![],
        vec!["--lista", vacia],
        vec!["--lista", solo_lf],
        vec![pedido.as_str(), "--lista"],
        vec![pedido.as_str(), solucion.as_str(), "--lista", vacia],
        vec!["--lista", "--lista"],
        vec!["--lista=x", pedido.as_str()],
        vec!["--", pedido.as_str(), solucion.as_str()],
        vec!["--otro", pedido.as_str(), solucion.as_str()],
        vec![pedido.as_str(), "--solucion.json"],
    ] {
        error_de_uso(args);
    }
    // Un solo guion no es una opción: es una ruta (ilegible, F).
    let (out, code) = correr(&[&pedido, "-x.json"]);
    assert!(out.starts_with("ERROR -x F "), "{out}");
    assert_eq!(code, 1);
}

/// FORMATO.md §5.1: un nombre de caso que no cumple el patrón de identificadores es error
/// de uso, aunque otros casos sean correctos y aunque el archivo no exista.
#[test]
fn nombre_de_caso_fuera_del_patron_es_error_de_uso() {
    let pedido = ejemplo("pedido-libre.json");
    let solucion = ejemplo("solucion-libre.json");
    let d = tmp("nombres-malos");
    fs::create_dir_all(&d).unwrap();
    let largo = format!("{}.json", "a".repeat(65));
    for nombre in [
        "con espacio.json",
        "ñ.json",
        ".json",
        "a+b.json",
        largo.as_str(),
    ] {
        let malo = d.join(nombre);
        error_de_uso([
            OsString::from(&pedido),
            OsString::from(&solucion),
            OsString::from(&pedido),
            malo.clone().into_os_string(),
        ]);
        let l = tmp("nombre-malo.tsv");
        fs::write(&l, format!("{pedido}\t{}\n", malo.display())).unwrap();
        error_de_uso([OsString::from("--lista"), l.into_os_string()]);
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        error_de_uso([
            OsString::from(&pedido),
            OsString::from_vec(b"no-utf8-\xff.json".to_vec()),
        ]);
    }
    // 64 caracteres sí cumplen el patrón.
    let s = d.join(format!("{}.json", "b".repeat(64)));
    fs::copy(&solucion, &s).unwrap();
    let (out, code) = correr(&[&pedido, s.to_str().unwrap()]);
    assert_eq!(
        out,
        format!("VALID {}\nRESUMEN validas=1 invalidas=0\n", "b".repeat(64))
    );
    assert_eq!(code, 0);
}

/// FORMATO.md §5.1: las rutas relativas, en los argumentos y en la lista, se resuelven
/// desde el directorio de trabajo, no desde el de la lista.
#[test]
fn rutas_relativas_desde_el_directorio_de_trabajo() {
    let d = tmp("relativas");
    fs::create_dir_all(d.join("sub")).unwrap();
    fs::copy(ejemplo("pedido-libre.json"), d.join("p.json")).unwrap();
    fs::copy(ejemplo("solucion-libre.json"), d.join("s.json")).unwrap();
    fs::write(d.join("sub/lista.tsv"), "p.json\ts.json\n").unwrap();
    let esperado = "VALID s\nRESUMEN validas=1 invalidas=0\n";
    for args in [vec!["p.json", "s.json"], vec!["--lista", "sub/lista.tsv"]] {
        let o = Command::new(BIN)
            .args(&args)
            .current_dir(&d)
            .output()
            .unwrap();
        assert_eq!(String::from_utf8(o.stdout).unwrap(), esperado, "{args:?}");
        assert_eq!(o.status.code(), Some(0), "{args:?}");
    }
}

/// FORMATO.md §5.5: si no se puede escribir la salida, código 2 (nunca otro, como el de un
/// pánico).
#[test]
fn salida_que_no_se_puede_escribir_codigo_2() {
    let (lector, escritor) = std::io::pipe().unwrap();
    drop(lector);
    let status = Command::new(BIN)
        .args([ejemplo("pedido-libre.json"), ejemplo("solucion-libre.json")])
        .stdout(escritor)
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(2));
}
