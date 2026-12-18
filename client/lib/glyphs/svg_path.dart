import 'dart:ui';

/// Reads SVG path data (every command of SVG 1.1 paths) into a [Path].
Path parseSvgPath(String data) => _SvgPathReader(data).read();

class _SvgPathReader {
  _SvgPathReader(this.data);

  final String data;
  final path = Path();
  var _index = 0;
  var _current = Offset.zero;
  var _subpathStart = Offset.zero;
  Offset? _lastCubicControl;
  Offset? _lastQuadraticControl;

  static final _number = RegExp(r'[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?');
  static const _commands = 'MmLlHhVvCcSsQqTtAaZz';

  Path read() {
    String? command;
    while (_skipSeparators()) {
      final char = data[_index];
      if (_commands.contains(char)) {
        command = char;
        _index++;
      } else if (command == null || command.toUpperCase() == 'Z') {
        throw FormatException('a number without a command', data, _index);
      }
      command = _apply(command);
    }
    return path;
  }

  /// Draws one segment and returns the command a bare number after it continues with.
  String _apply(String command) {
    final relative = command == command.toLowerCase();
    final origin = relative ? _current : Offset.zero;
    final cubicControl = _lastCubicControl;
    final quadraticControl = _lastQuadraticControl;
    _lastCubicControl = null;
    _lastQuadraticControl = null;
    switch (command.toUpperCase()) {
      case 'M':
        _current = origin + _point();
        _subpathStart = _current;
        path.moveTo(_current.dx, _current.dy);
        return relative ? 'l' : 'L';
      case 'L':
        _lineTo(origin + _point());
      case 'H':
        _lineTo(Offset((relative ? _current.dx : 0) + _readNumber(), _current.dy));
      case 'V':
        _lineTo(Offset(_current.dx, (relative ? _current.dy : 0) + _readNumber()));
      case 'C':
        _cubicTo(origin + _point(), origin + _point(), origin + _point());
      case 'S':
        final first = cubicControl == null ? _current : _current * 2 - cubicControl;
        _cubicTo(first, origin + _point(), origin + _point());
      case 'Q':
        _quadraticTo(origin + _point(), origin + _point());
      case 'T':
        final control = quadraticControl == null ? _current : _current * 2 - quadraticControl;
        _quadraticTo(control, origin + _point());
      case 'A':
        final radius = Radius.elliptical(_readNumber().abs(), _readNumber().abs());
        final rotation = _readNumber();
        final largeArc = _readFlag();
        final clockwise = _readFlag();
        final end = origin + _point();
        path.arcToPoint(end, radius: radius, rotation: rotation, largeArc: largeArc, clockwise: clockwise);
        _current = end;
      case 'Z':
        path.close();
        _current = _subpathStart;
    }
    return command;
  }

  void _lineTo(Offset point) {
    path.lineTo(point.dx, point.dy);
    _current = point;
  }

  void _cubicTo(Offset first, Offset second, Offset end) {
    path.cubicTo(first.dx, first.dy, second.dx, second.dy, end.dx, end.dy);
    _lastCubicControl = second;
    _current = end;
  }

  void _quadraticTo(Offset control, Offset end) {
    path.quadraticBezierTo(control.dx, control.dy, end.dx, end.dy);
    _lastQuadraticControl = control;
    _current = end;
  }

  Offset _point() => Offset(_readNumber(), _readNumber());

  double _readNumber() {
    _skipSeparators();
    final match = _number.matchAsPrefix(data, _index);
    if (match == null) throw FormatException('expected a number', data, _index);
    _index = match.end;
    return double.parse(match[0]!);
  }

  /// Arc flags are one digit each and may touch the next number ("a1 1 0 011 1").
  bool _readFlag() {
    _skipSeparators();
    final flag = _index < data.length ? data[_index] : '';
    if (flag != '0' && flag != '1') throw FormatException('expected an arc flag', data, _index);
    _index++;
    return flag == '1';
  }

  /// Skips spaces and commas; false at the end of the data.
  bool _skipSeparators() {
    while (_index < data.length && ' ,\t\n\r'.contains(data[_index])) {
      _index++;
    }
    return _index < data.length;
  }
}
