//! Contrato de la CLI (FORMATO.md §5.1 y §5.5).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::ffi::OsString;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn ejemplos() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ejemplos"))
}

/// Carpeta temporal propia de un test.
fn tmp(nombre: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nombre);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn ejecutar<I, S>(args: I) -> Output
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    Command::new(env!("CARGO_BIN_EXE_validator-b"))
        .args(args)
        .output()
        .unwrap()
}

fn salida(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}

#[track_caller]
fn error_de_uso(o: &Output) {
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stdout.is_empty(), "stdout: {}", salida(o));
    assert!(!o.stderr.is_empty());
}

fn pl() -> PathBuf {
    ejemplos().join("ejemplo-libre.pedido.json")
}

fn sl() -> PathBuf {
    ejemplos().join("ejemplo-libre.solucion.json")
}

#[test]
fn errores_de_uso_por_argumentos() {
    error_de_uso(&ejecutar::<[&str; 0], &str>([]));
    error_de_uso(&ejecutar([pl()]));
    error_de_uso(&ejecutar([pl(), sl(), pl()]));
    error_de_uso(&ejecutar(["--lista"]));
    error_de_uso(&ejecutar([PathBuf::from("--lista"), pl(), sl()]));
}

#[test]
fn errores_de_uso_por_la_lista() {
    let d = tmp("lista-mala");
    error_de_uso(&ejecutar([PathBuf::from("--lista"), d.join("no-existe")]));
    let p = pl().display().to_string();
    let s = sl().display().to_string();
    let casos: Vec<(&str, Vec<u8>)> = vec![
        ("no-utf8", vec![0xFF, b'\n']),
        ("sin-tab", format!("{p} {s}\n").into_bytes()),
        ("dos-tabs", format!("{p}\t{s}\t{s}\n").into_bytes()),
        ("pedido-vacio", format!("\t{s}\n").into_bytes()),
        ("solucion-vacia", format!("{p}\t\n").into_bytes()),
        ("cr", format!("{p}\t{s}\r\n").into_bytes()),
        ("cr-en-linea-vacia", format!("{p}\t{s}\n\r\n").into_bytes()),
        ("espacios", format!("{p}\t{s}\n  \n").into_bytes()),
        // Un error de uso en la última línea: ni una línea de caso.
        ("mala-al-final", format!("{p}\t{s}\nmal\n").into_bytes()),
    ];
    for (nombre, contenido) in casos {
        let f = d.join(nombre);
        std::fs::write(&f, contenido).unwrap();
        let o = ejecutar([PathBuf::from("--lista"), f]);
        error_de_uso(&o);
    }
    // Un directorio no se puede leer como lista.
    error_de_uso(&ejecutar([PathBuf::from("--lista"), d]));
}

#[test]
fn lista_valida() {
    let d = tmp("lista-buena");
    let f = d.join("lista");
    let e = ejemplos();
    let contenido = format!(
        "\n{}\t{}\n\n{}\t{}",
        e.join("ejemplo-libre.pedido.json").display(),
        e.join("ejemplo-libre.solucion.json").display(),
        e.join("ejemplo-g2.pedido.json").display(),
        e.join("ejemplo-g2.solucion.json").display(),
    );
    std::fs::write(&f, contenido).unwrap();
    let o = ejecutar([PathBuf::from("--lista"), f]);
    assert_eq!(
        salida(&o),
        "VALID ejemplo-libre.solucion\nVALID ejemplo-g2.solucion\nRESUMEN validas=2 invalidas=0\n"
    );
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn nombres_de_caso_y_codigo_1() {
    let d = tmp("nombres");
    let s = std::fs::read(sl()).unwrap();
    for n in ["a.json", "b.JSON", "c.txt", "d.json.json", "e", "f.json"] {
        std::fs::write(d.join(n), &s).unwrap();
    }
    let mut args = Vec::new();
    for n in ["a.json", "b.JSON", "c.txt", "d.json.json", "e"] {
        args.push(pl());
        args.push(d.join(n));
    }
    // Pedido ilegible: F, y se sigue con los demás casos.
    args.push(d.join("no-existe.json"));
    args.push(d.join("f.json"));
    // Solución ilegible.
    args.push(pl());
    args.push(d.join("falta.json"));
    let o = ejecutar(&args);
    let texto = salida(&o);
    let lineas: Vec<&str> = texto.lines().collect();
    assert_eq!(
        &lineas[..5],
        &[
            "VALID a",
            "VALID b.JSON",
            "VALID c.txt",
            "VALID d.json",
            "VALID e"
        ]
    );
    assert!(lineas[5].starts_with("ERROR f F "), "{}", lineas[5]);
    assert!(lineas[6].starts_with("ERROR falta F "), "{}", lineas[6]);
    assert_eq!(lineas[7], "RESUMEN validas=5 invalidas=2");
    assert_eq!(lineas.len(), 8);
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn una_linea_por_caso_con_regla() {
    let d = tmp("regla");
    let mut s: serde_json::Value = serde_json::from_slice(&std::fs::read(sl()).unwrap()).unwrap();
    s["aprovechamiento"]["num"] = serde_json::json!(1);
    std::fs::write(d.join("r21.json"), s.to_string()).unwrap();
    let o = ejecutar([pl(), d.join("r21.json")]);
    let texto = salida(&o);
    let lineas: Vec<&str> = texto.lines().collect();
    assert_eq!(lineas.len(), 2);
    assert!(lineas[0].starts_with("ERROR r21 R21 "), "{}", lineas[0]);
    assert_eq!(lineas[1], "RESUMEN validas=0 invalidas=1");
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn ejecutar_en_proceso() {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let args: Vec<OsString> = vec![pl().into(), sl().into()];
    assert_eq!(validator_b::ejecutar(&args, &mut out, &mut err), 0);
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "VALID ejemplo-libre.solucion\nRESUMEN validas=1 invalidas=0\n"
    );
    assert!(err.is_empty());
}

/// FORMATO.md §5.5: ningún caso y argumentos que empiezan por `--` (salvo `--lista` como
/// primer argumento) son errores de uso.
#[test]
fn errores_de_uso_sin_casos_y_argumentos_con_guiones() {
    let d = tmp("sin-casos");
    let vacia = d.join("vacia");
    std::fs::write(&vacia, "").unwrap();
    let solo_lf = d.join("solo-lf");
    std::fs::write(&solo_lf, "\n\n").unwrap();
    let o = |s: &str| PathBuf::from(s);
    for args in [
        vec![o("--lista"), vacia.clone()],
        vec![o("--lista"), solo_lf],
        vec![pl(), o("--lista")],
        vec![pl(), sl(), o("--lista"), vacia],
        vec![o("--lista"), o("--lista")],
        vec![o("--lista=x"), pl()],
        vec![o("--"), pl(), sl()],
        vec![o("--otro"), pl(), sl()],
        vec![pl(), o("--solucion.json")],
    ] {
        error_de_uso(&ejecutar(&args));
    }
    // Un solo guion no es una opción: es una ruta (ilegible, F).
    let r = ejecutar([pl(), o("-x.json")]);
    assert!(salida(&r).starts_with("ERROR -x F "), "{}", salida(&r));
    assert_eq!(r.status.code(), Some(1));
}

/// FORMATO.md §5.1: un nombre de caso que no cumple el patrón de identificadores es error
/// de uso, aunque otros casos sean correctos y aunque el archivo no exista.
#[test]
fn nombre_de_caso_fuera_del_patron_es_error_de_uso() {
    let d = tmp("nombres-malos");
    let largo = format!("{}.json", "a".repeat(65));
    let nombres = [
        "con espacio.json",
        "ñ.json",
        ".json",
        "a+b.json",
        "tab\t.json",
        &largo,
    ];
    for nombre in nombres {
        let malo = d.join(nombre);
        error_de_uso(&ejecutar([pl(), sl(), pl(), malo.clone()]));
        let l = d.join("lista");
        std::fs::write(&l, format!("{}\t{}\n", pl().display(), malo.display())).unwrap();
        error_de_uso(&ejecutar([PathBuf::from("--lista"), l]));
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        error_de_uso(&ejecutar([
            pl().into_os_string(),
            OsString::from_vec(b"no-utf8-\xff.json".to_vec()),
        ]));
    }
    // 64 caracteres sí cumplen el patrón.
    let s = d.join(format!("{}.json", "b".repeat(64)));
    std::fs::copy(sl(), &s).unwrap();
    let r = ejecutar([pl(), s]);
    assert_eq!(
        salida(&r),
        format!("VALID {}\nRESUMEN validas=1 invalidas=0\n", "b".repeat(64))
    );
    assert_eq!(r.status.code(), Some(0));
}

/// FORMATO.md §5.1: las rutas relativas, en los argumentos y en la lista, se resuelven
/// desde el directorio de trabajo, no desde el de la lista.
#[test]
fn rutas_relativas_desde_el_directorio_de_trabajo() {
    let d = tmp("relativas");
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::copy(pl(), d.join("p.json")).unwrap();
    std::fs::copy(sl(), d.join("s.json")).unwrap();
    std::fs::write(d.join("sub/lista"), "p.json\ts.json\n").unwrap();
    for args in [["p.json", "s.json"], ["--lista", "sub/lista"]] {
        let r = Command::new(env!("CARGO_BIN_EXE_validator-b"))
            .args(args)
            .current_dir(&d)
            .output()
            .unwrap();
        assert_eq!(
            salida(&r),
            "VALID s\nRESUMEN validas=1 invalidas=0\n",
            "{args:?}"
        );
        assert_eq!(r.status.code(), Some(0), "{args:?}");
    }
}

/// FORMATO.md §5.5: si no se puede escribir la salida, código 2 (nunca otro, como el de un
/// pánico).
///
/// En macOS, `std::io::pipe` marca CLOEXEC después de crear la tubería: un proceso que otro
/// test lance entretanto hereda el lector y, mientras viva, escribir no da error. Por eso se
/// espera a que la tubería esté rota de verdad (ya no puede dejar de estarlo).
#[test]
fn salida_que_no_se_puede_escribir_codigo_2() {
    let (lector, mut escritor) = std::io::pipe().unwrap();
    drop(lector);
    let limite = Instant::now() + Duration::from_secs(30);
    loop {
        match escritor.write(b"x") {
            Err(e) if e.kind() == ErrorKind::BrokenPipe => break,
            r => assert_eq!(r.unwrap(), 1),
        }
        assert!(Instant::now() < limite, "el lector sigue abierto");
        std::thread::sleep(Duration::from_millis(10));
    }
    let status = Command::new(env!("CARGO_BIN_EXE_validator-b"))
        .args([pl(), sl()])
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
    let d = tmp("segmento");
    std::fs::copy(sl(), d.join("caso.json")).unwrap();
    let ds = d.to_str().unwrap();
    for ruta in [format!("{ds}/caso.json/"), format!("{ds}//")] {
        error_de_uso(&ejecutar([pl(), PathBuf::from(&ruta)]));
        let l = d.join("lista");
        std::fs::write(&l, format!("{}\t{ruta}\n", pl().display())).unwrap();
        error_de_uso(&ejecutar([PathBuf::from("--lista"), l]));
    }
    let r = ejecutar([pl(), PathBuf::from(format!("{ds}/./caso.json"))]);
    assert_eq!(salida(&r), "VALID caso\nRESUMEN validas=1 invalidas=0\n");
    assert_eq!(r.status.code(), Some(0));
}

/// FORMATO.md §5.1 y §5.5: un nombre de caso `.` o `..` es error de uso, aunque cumpla el
/// patrón de identificadores.
#[test]
fn nombre_de_caso_punto_o_dos_puntos_es_error_de_uso() {
    let d = tmp("puntos");
    let ds = d.to_str().unwrap();
    for ruta in [
        ".".to_owned(),
        "..".to_owned(),
        format!("{ds}/."),
        format!("{ds}/.."),
        format!("{ds}/..json"),
        format!("{ds}/...json"),
    ] {
        error_de_uso(&ejecutar([pl(), PathBuf::from(&ruta)]));
        let l = d.join("lista");
        std::fs::write(&l, format!("{}\t{ruta}\n", pl().display())).unwrap();
        error_de_uso(&ejecutar([PathBuf::from("--lista"), l]));
    }
}

/// FORMATO.md §5.5: con código 0 o 1, la última línea es siempre `RESUMEN`.
#[test]
fn codigo_0_o_1_siempre_con_resumen() {
    let d = tmp("resumen");
    let malo = d.join("malo.json");
    std::fs::write(&malo, "{").unwrap();
    for (solucion, esperado) in [(sl(), 0), (malo, 1)] {
        let r = ejecutar([pl(), solucion]);
        let texto = salida(&r);
        assert_eq!(r.status.code(), Some(esperado), "{texto}");
        let ultima = texto.lines().last().unwrap_or("");
        assert!(ultima.starts_with("RESUMEN validas="), "{texto}");
        assert!(texto.ends_with('\n'), "{texto}");
    }
}

/// FORMATO.md §5.5 (texto de la salida descartada): una salida que se descarta
/// sin error no es un fallo y el código es el de los casos. Cubre
/// judge/casos/ataque-1 (stdout cerrado, `>&-`, que el runtime sustituye por
/// `/dev/null`) y ataque-2 (`1<>/dev/null`): 0 con un par válido y 1 con uno
/// inválido. Una escritura que devuelve error (stdout de solo lectura, EBADF)
/// sí da 2.
#[test]
fn salida_descartada_sin_error_da_el_codigo_de_los_casos() {
    let casos = Path::new(env!("CARGO_MANIFEST_DIR")).join("../casos");
    let d = tmp("descartada");
    let malo = d.join("malo.json");
    std::fs::write(&malo, "{").unwrap();
    let bin = env!("CARGO_BIN_EXE_validator-b");
    let codigo = |c: &mut Command| c.stderr(Stdio::null()).status().unwrap().code();
    let mut pares = Vec::new();
    for n in [1, 2] {
        let p = casos.join(format!("ataque-{n}.pedido.json"));
        pares.push((
            p.clone(),
            casos.join(format!("ataque-{n}.solucion.json")),
            0,
        ));
        pares.push((p, malo.clone(), 1));
    }
    for (p, s, esperado) in &pares {
        for redir in [">&-", "1<>/dev/null", ">/dev/null"] {
            let mut c = Command::new("sh");
            c.arg("-c")
                .arg(format!(r#"exec "$@" {redir}"#))
                .arg("sh")
                .arg(bin)
                .arg(p)
                .arg(s);
            assert_eq!(codigo(&mut c), Some(*esperado), "{redir} {}", s.display());
        }
        let mut lectura = Command::new(bin);
        lectura
            .arg(p)
            .arg(s)
            .stdout(std::fs::File::open(p).unwrap());
        assert_eq!(codigo(&mut lectura), Some(2), "{}", s.display());
    }
    let r = ejecutar([&pares[0].0, &pares[0].1]);
    assert_eq!(
        salida(&r),
        "VALID ataque-1.solucion\nRESUMEN validas=1 invalidas=0\n"
    );
    assert_eq!(r.status.code(), Some(0));
}

/// FORMATO.md §5.5 (texto de los nombres repetidos): dos casos de la misma
/// invocación con el mismo nombre, comparados byte a byte, son error de uso,
/// por argumentos y con `--lista`.
#[test]
fn nombres_de_caso_repetidos_son_error_de_uso() {
    let d = tmp("repetidos");
    std::fs::create_dir_all(d.join("a")).unwrap();
    std::fs::create_dir_all(d.join("b")).unwrap();
    for f in ["a/s.json", "b/s.json", "a/s", "a/S.json"] {
        std::fs::copy(sl(), d.join(f)).unwrap();
    }
    let repetidos = [
        (d.join("a/s.json"), d.join("b/s.json")),
        (d.join("a/s.json"), d.join("a/s.json")),
        (d.join("a/s.json"), d.join("a/s")),
    ];
    for (s1, s2) in &repetidos {
        error_de_uso(&ejecutar([pl(), s1.clone(), pl(), s2.clone()]));
        let l = d.join("lista");
        std::fs::write(
            &l,
            format!(
                "{p}\t{}\n{p}\t{}\n",
                s1.display(),
                s2.display(),
                p = pl().display()
            ),
        )
        .unwrap();
        error_de_uso(&ejecutar([PathBuf::from("--lista"), l]));
    }
    let r = ejecutar([pl(), d.join("a/s.json"), pl(), d.join("a/S.json")]);
    assert_eq!(
        salida(&r),
        "VALID s\nVALID S\nRESUMEN validas=2 invalidas=0\n"
    );
    assert_eq!(r.status.code(), Some(0));
}
