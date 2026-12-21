// To parse this JSON data, do
//
//     final actionMessage = actionMessageFromJson(jsonString);
//     final appsMessage = appsMessageFromJson(jsonString);
//     final closeMessage = closeMessageFromJson(jsonString);
//     final helloMessage = helloMessageFromJson(jsonString);
//     final needsUserMessage = needsUserMessageFromJson(jsonString);
//     final openMessage = openMessageFromJson(jsonString);
//     final patchMessage = patchMessageFromJson(jsonString);
//     final resultMessage = resultMessageFromJson(jsonString);
//     final screenMessage = screenMessageFromJson(jsonString);
//     final welcomeMessage = welcomeMessageFromJson(jsonString);

import 'dart:convert';

ActionMessage actionMessageFromJson(String str) => ActionMessage.fromJson(json.decode(str));

String actionMessageToJson(ActionMessage data) => json.encode(data.toJson());

AppsMessage appsMessageFromJson(String str) => AppsMessage.fromJson(json.decode(str));

String appsMessageToJson(AppsMessage data) => json.encode(data.toJson());

CloseMessage closeMessageFromJson(String str) => CloseMessage.fromJson(json.decode(str));

String closeMessageToJson(CloseMessage data) => json.encode(data.toJson());

HelloMessage helloMessageFromJson(String str) => HelloMessage.fromJson(json.decode(str));

String helloMessageToJson(HelloMessage data) => json.encode(data.toJson());

NeedsUserMessage needsUserMessageFromJson(String str) => NeedsUserMessage.fromJson(json.decode(str));

String needsUserMessageToJson(NeedsUserMessage data) => json.encode(data.toJson());

OpenMessage openMessageFromJson(String str) => OpenMessage.fromJson(json.decode(str));

String openMessageToJson(OpenMessage data) => json.encode(data.toJson());

PatchMessage patchMessageFromJson(String str) => PatchMessage.fromJson(json.decode(str));

String patchMessageToJson(PatchMessage data) => json.encode(data.toJson());

ResultMessage resultMessageFromJson(String str) => ResultMessage.fromJson(json.decode(str));

String resultMessageToJson(ResultMessage data) => json.encode(data.toJson());

ScreenMessage screenMessageFromJson(String str) => ScreenMessage.fromJson(json.decode(str));

String screenMessageToJson(ScreenMessage data) => json.encode(data.toJson());

WelcomeMessage welcomeMessageFromJson(String str) => WelcomeMessage.fromJson(json.decode(str));

String welcomeMessageToJson(WelcomeMessage data) => json.encode(data.toJson());

class ActionMessage {
  final String action;

  ///The version of the item the action acts on, for the clash rules.
  final int? base;

  ///UUIDv7, made by the client; the runner applies each id once (Rule 5).
  final String id;
  final Map<String, dynamic>? params;
  final String screen;

  ActionMessage({required this.action, this.base, required this.id, this.params, required this.screen});

  factory ActionMessage.fromJson(Map<String, dynamic> json) => ActionMessage(
    action: json["action"],
    base: json["base"],
    id: json["id"],
    params: Map.from(json["params"]!).map((k, v) => MapEntry<String, dynamic>(k, v)),
    screen: json["screen"],
  );

  Map<String, dynamic> toJson() => {
    "action": action,
    "base": base,
    "id": id,
    "params": Map.from(params!).map((k, v) => MapEntry<String, dynamic>(k, v)),
    "screen": screen,
  };
}

class AppsMessage {
  final List<AppEntry> apps;

  AppsMessage({required this.apps});

  factory AppsMessage.fromJson(Map<String, dynamic> json) =>
      AppsMessage(apps: List<AppEntry>.from(json["apps"].map((x) => AppEntry.fromJson(x))));

  Map<String, dynamic> toJson() => {"apps": List<dynamic>.from(apps.map((x) => x.toJson()))};
}

class AppEntry {
  final Badge? badge;
  final String glyph;
  final String name;

  ///The screen opened when the user opens the app.
  final String start;
  final String title;

  AppEntry({this.badge, required this.glyph, required this.name, required this.start, required this.title});

  factory AppEntry.fromJson(Map<String, dynamic> json) => AppEntry(
    badge: badgeValues.map[json["badge"]],
    glyph: json["glyph"],
    name: json["name"],
    start: json["start"],
    title: json["title"],
  );

  Map<String, dynamic> toJson() => {
    "badge": badgeValues.reverse[badge],
    "glyph": glyph,
    "name": name,
    "start": start,
    "title": title,
  };
}

///The mark on an app or row that something waits: new items, or something due.
enum Badge { DUE, NEW }

final badgeValues = EnumValues({"Due": Badge.DUE, "New": Badge.NEW});

class CloseMessage {
  final String screen;

  CloseMessage({required this.screen});

  factory CloseMessage.fromJson(Map<String, dynamic> json) => CloseMessage(screen: json["screen"]);

  Map<String, dynamic> toJson() => {"screen": screen};
}

class HelloMessage {
  final int catalog;
  final String clientVersion;
  final int protocol;

  ///Screens the client has saved, with their versions.
  final List<SavedScreen>? saved;

  HelloMessage({required this.catalog, required this.clientVersion, required this.protocol, this.saved});

  factory HelloMessage.fromJson(Map<String, dynamic> json) => HelloMessage(
    catalog: json["catalog"],
    clientVersion: json["client_version"],
    protocol: json["protocol"],
    saved: json["saved"] == null ? [] : List<SavedScreen>.from(json["saved"]!.map((x) => SavedScreen.fromJson(x))),
  );

  Map<String, dynamic> toJson() => {
    "catalog": catalog,
    "client_version": clientVersion,
    "protocol": protocol,
    "saved": saved == null ? [] : List<dynamic>.from(saved!.map((x) => x.toJson())),
  };
}

class SavedScreen {
  final String screen;
  final int version;

  SavedScreen({required this.screen, required this.version});

  factory SavedScreen.fromJson(Map<String, dynamic> json) =>
      SavedScreen(screen: json["screen"], version: json["version"]);

  Map<String, dynamic> toJson() => {"screen": screen, "version": version};
}

///An account of `app` needs the user (SPEC 8.6): the client shows it as a notification;
///the app's own screen draws the step.
class NeedsUserMessage {
  final String account;

  ///The app's process name.
  final String app;

  ///The connector's step as it sent it (`kind` plus its fields).
  final dynamic step;

  NeedsUserMessage({required this.account, required this.app, required this.step});

  factory NeedsUserMessage.fromJson(Map<String, dynamic> json) =>
      NeedsUserMessage(account: json["account"], app: json["app"], step: json["step"]);

  Map<String, dynamic> toJson() => {"account": account, "app": app, "step": step};
}

class OpenMessage {
  final String screen;

  OpenMessage({required this.screen});

  factory OpenMessage.fromJson(Map<String, dynamic> json) => OpenMessage(screen: json["screen"]);

  Map<String, dynamic> toJson() => {"screen": screen};
}

class PatchMessage {
  final int from;

  ///RFC 6902 operations on the document.
  final List<dynamic> operations;
  final String screen;
  final int to;

  PatchMessage({required this.from, required this.operations, required this.screen, required this.to});

  factory PatchMessage.fromJson(Map<String, dynamic> json) => PatchMessage(
    from: json["from"],
    operations: List<dynamic>.from(json["operations"].map((x) => x)),
    screen: json["screen"],
    to: json["to"],
  );

  Map<String, dynamic> toJson() => {
    "from": from,
    "operations": List<dynamic>.from(operations.map((x) => x)),
    "screen": screen,
    "to": to,
  };
}

class ResultMessage {
  final String id;
  final String? reason;
  final ActionStatus status;

  ResultMessage({required this.id, this.reason, required this.status});

  factory ResultMessage.fromJson(Map<String, dynamic> json) =>
      ResultMessage(id: json["id"], reason: json["reason"], status: actionStatusValues.map[json["status"]]!);

  Map<String, dynamic> toJson() => {"id": id, "reason": reason, "status": actionStatusValues.reverse[status]};
}

///Not known whether the outside service applied it (SPEC 7.2).
enum ActionStatus { DONE, FAILED, REFUSED, UNKNOWN }

final actionStatusValues = EnumValues({
  "done": ActionStatus.DONE,
  "failed": ActionStatus.FAILED,
  "refused": ActionStatus.REFUSED,
  "unknown": ActionStatus.UNKNOWN,
});

class ScreenMessage {
  ///The client resolves pointers before it reads props, so it takes the document as
  ///plain JSON.
  final dynamic document;

  ScreenMessage({required this.document});

  factory ScreenMessage.fromJson(Map<String, dynamic> json) => ScreenMessage(document: json["document"]);

  Map<String, dynamic> toJson() => {"document": document};
}

class WelcomeMessage {
  final int protocol;

  ///The protocol major differs: the client draws its own "Update AIO" screen.
  final bool? refused;
  final String runnerVersion;

  WelcomeMessage({required this.protocol, this.refused, required this.runnerVersion});

  factory WelcomeMessage.fromJson(Map<String, dynamic> json) =>
      WelcomeMessage(protocol: json["protocol"], refused: json["refused"], runnerVersion: json["runner_version"]);

  Map<String, dynamic> toJson() => {"protocol": protocol, "refused": refused, "runner_version": runnerVersion};
}

class EnumValues<T> {
  Map<String, T> map;
  late Map<T, String> reverseMap;

  EnumValues(this.map);

  Map<T, String> get reverse {
    reverseMap = map.map((k, v) => MapEntry(v, k));
    return reverseMap;
  }
}
