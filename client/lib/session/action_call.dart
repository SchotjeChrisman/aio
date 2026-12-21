/// What an element's event runs: an element's `on` entry (protocol screen.rs `ActionCall`).
/// The screen document reaches the client as plain JSON, so this reads it from there.
class ActionCall {
  const ActionCall({
    required this.action,
    this.params = const {},
    this.optimistic = const [],
    this.queueable = false,
  });

  factory ActionCall.fromJson(Map<String, dynamic> json) => ActionCall(
    action: json['action'] as String,
    params: (json['params'] as Map<String, dynamic>?) ?? const {},
    optimistic: (json['optimistic'] as List<Object?>?) ?? const [],
    queueable: (json['queueable'] as bool?) ?? false,
  );

  final String action;
  final Map<String, dynamic> params;

  /// RFC 6902 operations on the screen's state, shown at once until the result (SPEC 7.4).
  final List<Object?> optimistic;

  /// May wait in the outbox while the runner is out of reach (SPEC 7.3).
  final bool queueable;
}

/// The built-in actions the client handles itself (SPEC 5.3).
const navigateAction = 'navigate';
const backAction = 'back';
