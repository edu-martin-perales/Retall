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

/// FORMATO.md §5.1: el nombre del caso es el último segmento de la ruta tal como se escribe,
/// sin normalizarla. Una ruta que acaba en `/` da un nombre vacío (error de uso).
#[test]
fn nombre_de_caso_es_el_ultimo_segmento_sin_normalizar() {
    let pedido = ejemplo("pedido-libre.json");
    let d = tmp("segmento");
    fs::create_dir_all(&d).unwrap();
    fs::copy(ejemplo("solucion-libre.json"), d.join("caso.json")).unwrap();
    let d = d.to_str().unwrap();
    for ruta in [format!("{d}/caso.json/"), format!("{d}//")] {
        error_de_uso([pedido.as_str(), ruta.as_str()]);
        let l = tmp("segmento.tsv");
        fs::write(&l, format!("{pedido}\t{ruta}\n")).unwrap();
        error_de_uso([OsString::from("--lista"), l.into_os_string()]);
    }
    let (out, code) = correr(&[&pedido, &format!("{d}/./caso.json")]);
    assert_eq!(out, "VALID caso\nRESUMEN validas=1 invalidas=0\n");
    assert_eq!(code, 0);
}

/// FORMATO.md §5.1 y §5.5: un nombre de caso `.` o `..` es error de uso, aunque cumpla el
/// patrón de identificadores.
#[test]
fn nombre_de_caso_punto_o_dos_puntos_es_error_de_uso() {
    let pedido = ejemplo("pedido-libre.json");
    let d = tmp("puntos");
    fs::create_dir_all(&d).unwrap();
    let d = d.to_str().unwrap();
    for ruta in [
        ".".to_owned(),
        "..".to_owned(),
        format!("{d}/."),
        format!("{d}/.."),
        format!("{d}/..json"),
        format!("{d}/...json"),
    ] {
        error_de_uso([pedido.as_str(), ruta.as_str()]);
        let l = tmp("puntos.tsv");
        fs::write(&l, format!("{pedido}\t{ruta}\n")).unwrap();
        error_de_uso([OsString::from("--lista"), l.into_os_string()]);
    }
}

/// FORMATO.md §5.5: con código 0 o 1, la última línea es siempre `RESUMEN`.
#[test]
fn codigo_0_o_1_siempre_con_resumen() {
    let pedido = ejemplo("pedido-libre.json");
    let malo = tmp("resumen-malo.json");
    fs::write(&malo, "{").unwrap();
    for (solucion, esperado) in [
        (ejemplo("solucion-libre.json"), 0),
        (malo.to_str().unwrap().to_owned(), 1),
    ] {
        let (out, code) = correr(&[&pedido, &solucion]);
        assert_eq!(code, esperado, "{out}");
        let ultima = out.lines().last().unwrap_or("");
        assert!(ultima.starts_with("RESUMEN validas="), "{out}");
        assert!(out.ends_with('\n'), "{out}");
    }
}

/// FORMATO.md §5.5 (texto de la salida descartada). Una salida que se descarta sin error no es
/// un fallo: el código es el de los casos. Cubre judge/casos/ataque-1 (descriptor 1 cerrado,
/// `>&-`, que el runtime sustituye por `/dev/null`) y ataque-2 (`1<>/dev/null`), los dos 0 con
/// un par válido y 1 con uno inválido. Una escritura que devuelve error (descriptor 1 de solo
/// lectura, EBADF) sí da 2.
#[test]
fn salida_descartada_sin_error_da_el_codigo_de_los_casos() {
    let casos = format!("{}/../casos", env!("CARGO_MANIFEST_DIR"));
    let malo = tmp("descartada-malo.json");
    fs::write(&malo, "{").unwrap();
    let malo = malo.to_str().unwrap().to_owned();
    let mut pares = Vec::new();
    for n in [1, 2] {
        let pedido = format!("{casos}/ataque-{n}.pedido.json");
        pares.push((
            pedido.clone(),
            format!("{casos}/ataque-{n}.solucion.json"),
            0,
        ));
        pares.push((pedido, malo.clone(), 1));
    }
    for (pedido, solucion, esperado) in &pares {
        for redir in [">&-", "1<>/dev/null", ">/dev/null"] {
            let status = Command::new("/bin/sh")
                .args([
                    "-c",
                    &format!("exec \"$0\" \"$@\" {redir}"),
                    BIN,
                    pedido,
                    solucion,
                ])
                .stderr(Stdio::null())
                .status()
                .unwrap();
            assert_eq!(status.code(), Some(*esperado), "{redir} {solucion}");
        }
        let solo_lectura = Command::new(BIN)
            .args([pedido, solucion])
            .stdout(fs::File::open(pedido).unwrap())
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert_eq!(solo_lectura.code(), Some(2), "{solucion}");
    }
    let (out, code) = correr(&[&pares[0].0, &pares[0].1]);
    assert_eq!(
        out,
        "VALID ataque-1.solucion\nRESUMEN validas=1 invalidas=0\n"
    );
    assert_eq!(code, 0);
}

/// FORMATO.md §5.5 (texto de los nombres repetidos): dos casos de la misma invocación con el
/// mismo nombre, comparados byte a byte, son error de uso, por argumentos y con `--lista`.
#[test]
fn nombres_de_caso_repetidos_son_error_de_uso() {
    let pedido = ejemplo("pedido-libre.json");
    let d = tmp("repetidos");
    fs::create_dir_all(d.join("a")).unwrap();
    fs::create_dir_all(d.join("b")).unwrap();
    for f in ["a/s.json", "b/s.json", "a/s", "a/S.json"] {
        fs::copy(ejemplo("solucion-libre.json"), d.join(f)).unwrap();
    }
    let d = d.to_str().unwrap();
    let repetidos = [
        (format!("{d}/a/s.json"), format!("{d}/b/s.json")),
        (format!("{d}/a/s.json"), format!("{d}/a/s.json")),
        (format!("{d}/a/s.json"), format!("{d}/a/s")),
    ];
    for (s1, s2) in &repetidos {
        error_de_uso([pedido.as_str(), s1.as_str(), pedido.as_str(), s2.as_str()]);
        let l = tmp("repetidos.tsv");
        fs::write(&l, format!("{pedido}\t{s1}\n{pedido}\t{s2}\n")).unwrap();
        error_de_uso([OsString::from("--lista"), l.into_os_string()]);
    }
    let (out, code) = correr(&[
        &pedido,
        &format!("{d}/a/s.json"),
        &pedido,
        &format!("{d}/a/S.json"),
    ]);
    assert_eq!(out, "VALID s\nVALID S\nRESUMEN validas=2 invalidas=0\n");
    assert_eq!(code, 0);
}
