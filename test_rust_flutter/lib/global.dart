import 'dart:ffi';

import 'package:test_rust_flutter/generated/bindings.dart';

class Global {
  static RustLibBindings bindings = RustLibBindings(DynamicLibrary.open("libtest_android.so"));
}
