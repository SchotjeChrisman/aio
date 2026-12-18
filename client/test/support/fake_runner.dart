import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:aio_client/link/runner_connection.dart';
import 'package:aio_client/link/runner_link.dart';
import 'package:aio_client/session/client_session.dart';

/// A runner the tests script: it hands the link fake connections, records what the
/// client sends and delivers what a test says the runner sends.
class FakeRunner {
  final connections = <FakeConnection>[];

  /// Set to make the next connects fail as an unreachable runner does.
  var isReachable = true;

  FakeConnection get current => connections.last;

  /// Every message the client sent on any connection, decoded.
  List<Map<String, dynamic>> get sent => [for (final connection in connections) ...connection.sent];

  List<Map<String, dynamic>> sentOfType(String type) => sent.where((message) => message['type'] == type).toList();

  Future<RunnerConnection> connect() async {
    if (!isReachable) throw const SocketException('unreachable');
    final connection = FakeConnection();
    connections.add(connection);
    return connection;
  }

  void deliver(Map<String, dynamic> message) => current.deliver(message);

  void welcome({bool refused = false}) =>
      deliver({'type': 'welcome', 'runner_version': '0.1.0', 'protocol': 1, 'refused': refused});

  void apps(List<Map<String, dynamic>> apps) => deliver({'type': 'apps', 'apps': apps});

  void screen(Map<String, dynamic> document) => deliver({'type': 'screen', 'document': document});

  void patch(String screen, {required int from, required int to, required List<Map<String, dynamic>> operations}) =>
      deliver({'type': 'patch', 'screen': screen, 'from': from, 'to': to, 'operations': operations});

  void result(String id, String status, {String? reason}) =>
      deliver({'type': 'result', 'id': id, 'status': status, 'reason': ?reason});
}

class FakeConnection implements RunnerConnection {
  final _incoming = StreamController<String>();
  final sent = <Map<String, dynamic>>[];

  @override
  Stream<String> get incoming => _incoming.stream;

  @override
  void send(String frame) => sent.add(jsonDecode(frame) as Map<String, dynamic>);

  @override
  Future<void> close() async => unawaited(_incoming.close());

  bool get isClosed => _incoming.isClosed;

  void deliver(Map<String, dynamic> message) => _incoming.add(jsonEncode(message));

  /// The runner drops the connection.
  Future<void> drop() async => unawaited(_incoming.close());
}

/// A session over a [FakeRunner] whose action ids are action-1, action-2 ...
({FakeRunner runner, RunnerLink link, ClientSession session}) fakeSession() {
  final runner = FakeRunner();
  final link = RunnerLink(connect: runner.connect);
  var actions = 0;
  final session = ClientSession(link: link, newActionId: () => 'action-${++actions}');
  return (runner: runner, link: link, session: session);
}

const mailApp = {'name': 'app-mail', 'title': 'Mail', 'glyph': 'Mail', 'start': 'mail/inbox'};
