use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("org.listello.settings").qml_files([
        "qml/Main.qml",
        "qml/StripPicture.qml",
        "qml/WidgetOptions.qml",
        "qml/GeneralOptions.qml",
        "qml/IconPicker.qml",
        "qml/KeyField.qml",
    ]))
    .qt_module("Widgets")
    .qt_module("Quick")
    .qt_module("QuickControls2")
    .files(["src/bridge.rs", "src/tray.rs"])
    .cpp_file("cpp/app.cpp")
    .cpp_file("cpp/tray.cpp")
    .build();

    // cxx-qt lists Qt before the C++ archive. Repeat the libraries that provide
    // QQuickWindow and QApplication after it so GNU ld keeps them with --as-needed.
    // qt_full links QuickControls2, which need not add Quick to the link line.
    println!("cargo::rustc-link-lib=Qt6Quick");
    println!("cargo::rustc-link-lib=Qt6Widgets");
}
