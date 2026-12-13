use rust_anything::lang::{java, kotlin};

fn kotlin_blocker(path: &str, source: &str, name: &str) -> Option<String> {
    kotlin::exports(path, source)
        .into_iter()
        .find(|f| f.name == name)
        .expect("the function is exported")
        .blocker
}

fn java_blocker(path: &str, source: &str, name: &str) -> Option<String> {
    java::exports(path, source)
        .into_iter()
        .find(|f| f.name == name)
        .expect("the method is exported")
        .blocker
}

#[test]
fn kotlin_property_getter_runs_inside_the_caller() {
    // `age` takes nothing and its own text names no clock call; the getter it reads does.
    let clock =
        "val started: Long get() = System.currentTimeMillis()\n\nfun age(): Long = started\n";
    let why =
        kotlin_blocker("time.kt", clock, "age").expect("age reads the clock through `started`");
    assert!(why.contains("clock"), "{why}");

    // An initializer runs at load, so the port would hold another machine's value.
    let env = "val home: String = System.getenv(\"HOME\")\n\nfun homeDir(): String = home\n";
    let why = kotlin_blocker("home.kt", env, "homeDir").expect("homeDir reads the environment");
    assert!(why.contains("environment"), "{why}");

    // A property whose value is a literal carries no effect: the control must stay pure.
    let literal = "val started: Long = 5L\n\nfun age(): Long = started\n";
    assert_eq!(kotlin_blocker("literal.kt", literal, "age"), None);
}

#[test]
fn kotlin_property_chains_and_shadowing_are_read_correctly() {
    // The getter of `a` reads `b`, whose getter reads the clock.
    let chain = "val a: Long get() = b\nval b: Long get() = System.currentTimeMillis()\n\nfun age(): Long = a\n";
    let why =
        kotlin_blocker("chain.kt", chain, "age").expect("age reads the clock through two getters");
    assert!(why.contains("clock"), "{why}");

    // A parameter shadows the property, so the body reads the parameter.
    let shadow = "val started: Long get() = System.currentTimeMillis()\n\nfun shadow(started: Long): Long { return started }\n";
    assert_eq!(kotlin_blocker("shadow.kt", shadow, "shadow"), None);

    // The function's own name is not a read of the property with the same name.
    let named =
        "val started: Long get() = System.currentTimeMillis()\n\nfun started(): Int { return 1 }\n";
    assert_eq!(kotlin_blocker("named.kt", named, "started"), None);
}

#[test]
fn java_static_final_initialized_from_the_clock_is_not_pure() {
    let source = "public class T {\n  static final long START = System.currentTimeMillis();\n  public static long age() { return START; }\n}\n";
    let why = java_blocker("T.java", source, "age").expect("age reads a clock-derived constant");
    assert!(why.contains("static field"), "{why}");

    let literal = "public class T {\n  static final long START = 5L;\n  public static long age() { return START; }\n}\n";
    assert_eq!(java_blocker("T.java", literal, "age"), None);

    // A blank final field set in a static initializer runs at load too.
    let block = "public class T {\n  static final long START;\n  static { START = System.currentTimeMillis(); }\n  public static long age() { return START; }\n}\n";
    let why = java_blocker("T.java", block, "age").expect("age reads a clock-derived constant");
    assert!(why.contains("static field"), "{why}");
}
