import 'package:flutter/widgets.dart';

import '../session/action_call.dart';
import '../session/client_session.dart';
import 'bindings.dart';

typedef ChildBuilder = Widget? Function(String id, Bindings bindings);

/// One element of a screen document while it is built: its props resolved, its children,
/// and its events wired to its `on` handlers.
class ElementContext {
  ElementContext({
    required this.session,
    required this.screen,
    required this.id,
    required this.element,
    required this.bindings,
    required this.buildChild,
    required this.elementNamed,
    required this.isEmbedded,
    required this.hasShellHeader,
    required this.embedScreen,
  });

  final ClientSession session;
  final String screen;
  final String id;
  final Map<String, dynamic> element;
  final Bindings bindings;
  final ChildBuilder buildChild;

  /// Another element of the same document as sent, or null when there is no such element.
  final Map<String, dynamic>? Function(String id) elementNamed;

  /// Drawn inside another screen through an Embed, so it takes only the height it needs.
  final bool isEmbedded;

  /// The shell draws this screen's leading Header itself (the desktop's one header above
  /// both panes), so the screen leaves it out.
  final bool hasShellHeader;

  /// Draws another screen inside this one, kept open with the runner while shown.
  final Widget Function(String screen) embedScreen;

  Map<String, dynamic> get rawProps => (element['props'] as Map<String, dynamic>?) ?? const {};

  /// The props with their pointers resolved: what the generated `XxxProps.fromJson` reads.
  late final Map<String, dynamic> props = resolveBound(rawProps, bindings) as Map<String, dynamic>;

  List<String> get childIds => [for (final child in (element['children'] as List?) ?? const []) child as String];

  /// The type of another element of the same document, or null if it has none.
  String? elementType(String id) => elementNamed(id)?['type'] as String?;

  List<Widget> children() => [for (final child in childIds) ?buildChild(child, bindings)];

  /// What pressing runs for [event], or null when the element has no handler for it, so the
  /// component draws itself inert.
  VoidCallback? on(String event) {
    final call = _handler(event);
    if (call == null) return null;
    return () => run(call);
  }

  /// For an input's [event]: writes the new value to [prop]'s `$bindState` pointer (as
  /// [toJson] gives it), then runs the element's handler, if it has one.
  ValueChanged<T>? onValue<T>(String event, String prop, {Object? Function(T value)? toJson}) {
    final pointer = bindStatePointer(rawProps[prop]);
    final call = _handler(event);
    if (pointer == null && call == null) return null;
    return (value) {
      if (pointer != null) session.writeInput(screen, pointer, toJson == null ? value : toJson(value));
      if (call != null) run(call);
    };
  }

  /// The screen [event] opens with the built-in `navigate`, or null when it runs anything else.
  String? navigateTarget(String event) {
    final call = _handler(event);
    if (call == null || call.action != navigateAction) return null;
    final screen = resolveBound(call.params, bindings) as Map<String, dynamic>;
    return screen['screen'] as String?;
  }

  void run(ActionCall call) => runCall(session, screen, call, item: bindings.item);

  ActionCall? _handler(String event) {
    final handlers = element['on'];
    final call = handlers is Map ? handlers[event] : null;
    return call is Map<String, dynamic> ? ActionCall.fromJson(call) : null;
  }
}

/// Runs [call] on [screen] with its pointers read from the state shown now, which an input
/// may have changed since the element was built.
void runCall(ClientSession session, String screen, ActionCall call, {Object? item}) {
  final now = Bindings(state: session.screen(screen)?.state, item: item);
  session.run(
    screen,
    ActionCall(
      action: call.action,
      params: resolveBound(call.params, now) as Map<String, dynamic>,
      optimistic: resolveBound(call.optimistic, now) as List<Object?>,
      queueable: call.queueable,
    ),
  );
}
