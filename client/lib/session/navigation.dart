/// Where the user is: Home, the client's own Devices place, or an app with its stack of
/// screens, newest last. Each app keeps its own stack while another app is open, so switching
/// back is instant.
class Navigation {
  /// The open app's name, or null on Home or Devices.
  String? openApp;

  var isOnDevices = false;
  final _stacks = <String, List<String>>{};

  List<String> get openStack => _stacks[openApp] ?? const [];

  String? get openScreen => openStack.isEmpty ? null : openStack.last;

  /// Every screen in any stack: the screens the client keeps open with the runner.
  Set<String> get allScreens => {for (final stack in _stacks.values) ...stack};

  void showHome() {
    openApp = null;
    isOnDevices = false;
  }

  void showDevices() {
    openApp = null;
    isOnDevices = true;
  }

  /// Opens [app], on its own stack if it has one, else on [start].
  void showApp(String app, {required String start}) {
    openApp = app;
    isOnDevices = false;
    _stacks.putIfAbsent(app, () => [start]);
  }

  /// Opens [screen] in [app]'s stack right above [above], dropping the screens that were
  /// above it, and shows that app; on top of the stack when [above] is not in it.
  void push(String app, String screen, {required String start, String? above}) {
    showApp(app, start: start);
    final stack = _stacks[app]!;
    final aboveIndex = above == null ? -1 : stack.lastIndexOf(above);
    if (aboveIndex >= 0) stack.removeRange(aboveIndex + 1, stack.length);
    if (stack.last != screen) stack.add(screen);
  }

  /// Goes one screen back in the open app; false when already at its first screen.
  bool pop() {
    final stack = _stacks[openApp];
    if (stack == null || stack.length < 2) return false;
    stack.removeLast();
    return true;
  }

  /// Goes back to the screen at [index] of the open app's stack, dropping those above it.
  void popTo(int index) {
    final stack = _stacks[openApp];
    if (stack == null) return;
    final keep = index.clamp(0, stack.length - 1) + 1;
    stack.removeRange(keep, stack.length);
  }

  /// Forgets apps the runner no longer lists, leaving Home if the open one went.
  void keepOnly(Set<String> apps) {
    _stacks.removeWhere((app, _) => !apps.contains(app));
    if (openApp != null && !apps.contains(openApp)) openApp = null;
  }
}
