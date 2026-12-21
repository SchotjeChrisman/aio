/// Where an action in the outbox stands (SPEC 7.2, 7.3).
enum OutboxState {
  /// Not answered yet: sent when the link is up, again under the same id after a drop.
  waiting,

  /// The runner could not tell whether the outside service took it: the user checks, sends
  /// it again under a new id, or lets it go.
  unknown,
}

/// A queueable action the client keeps until its result: what the user did, on which
/// screen, and when.
class OutboxItem {
  const OutboxItem({
    required this.id,
    required this.screen,
    required this.action,
    required this.params,
    required this.madeAt,
    this.state = OutboxState.waiting,
  });

  factory OutboxItem.fromJson(Map<String, dynamic> json) => OutboxItem(
    id: json['id'] as String,
    screen: json['screen'] as String,
    action: json['action'] as String,
    params: json['params'] as Map<String, dynamic>,
    madeAt: DateTime.fromMillisecondsSinceEpoch(json['made_at'] as int, isUtc: true),
    state: OutboxState.values.byName(json['state'] as String),
  );

  /// The action id (UUIDv7) the runner applies once.
  final String id;
  final String screen;
  final String action;
  final Map<String, dynamic> params;
  final DateTime madeAt;
  final OutboxState state;

  OutboxItem withState(OutboxState state) =>
      OutboxItem(id: id, screen: screen, action: action, params: params, madeAt: madeAt, state: state);

  /// The same action as a new one: another id, made now, waiting.
  OutboxItem again({required String id, required DateTime now}) =>
      OutboxItem(id: id, screen: screen, action: action, params: params, madeAt: now);

  /// The `action` message the runner takes (SPEC 4).
  Map<String, dynamic> toMessage() => {'id': id, 'screen': screen, 'action': action, 'params': params};

  Map<String, dynamic> toJson() => {
    'id': id,
    'screen': screen,
    'action': action,
    'params': params,
    'made_at': madeAt.millisecondsSinceEpoch,
    'state': state.name,
  };
}
