/// Screen documents like the Mail app's, written as the runner sends them.
library;

Map<String, dynamic> inboxDocument({int version = 1, String firstSubject = 'Dinner on Friday?'}) => {
  'screen': 'mail/inbox',
  'version': version,
  'catalog': 1,
  'root': 'page',
  'state': {
    'threads': [
      {'sender': 'Mara Lind', 'subject': firstSubject, 'time': '09:41', 'unread': true, 'screen': 'mail/thread/t1'},
      {'sender': 'City Library', 'subject': 'Your loan ends', 'time': '08:12', 'unread': false, 'screen': 'mail/thread/t2'},
    ],
  },
  'elements': {
    'page': {
      'type': 'Screen',
      'props': {},
      'children': ['header', 'rows'],
    },
    'header': {
      'type': 'Header',
      'props': {
        'place': 'Desktop',
        'trail': ['Mail'],
        'title': 'Inbox',
      },
    },
    'rows': {
      'type': 'List',
      'props': {
        'items': {r'$state': '/threads'},
        'template': 'row',
      },
    },
    'row': {
      'type': 'MailRow',
      'props': {
        'sender': {r'$item': '/sender'},
        'subject': {r'$item': '/subject'},
        'time': {r'$item': '/time'},
        'unread': {r'$item': '/unread'},
      },
      'on': {
        'press': {
          'action': 'navigate',
          'params': {
            'screen': {r'$item': '/screen'},
          },
        },
      },
    },
  },
};

const markReadOperations = [
  {'op': 'replace', 'path': '/thread/unread', 'value': false},
  {'op': 'replace', 'path': '/thread/read', 'value': true},
];

/// A thread with one of "Mark as read" and "Mark as unread" shown, a draft reply bound to
/// its state, and an `open` event on the Screen.
Map<String, dynamic> threadDocument({int version = 1, bool unread = true, List<Map<String, dynamic>>? extra}) => {
  'screen': 'mail/thread/t1',
  'version': version,
  'catalog': 1,
  'root': 'page',
  'state': {
    'thread': {'id': 't1', 'subject': 'Dinner on Friday?', 'unread': unread, 'read': !unread},
    'draft': {'text': ''},
  },
  'elements': {
    'page': {
      'type': 'Screen',
      'props': {},
      'children': ['header', 'markRead', 'markUnread', 'reply', 'send', 'back', ...?extra?.map((e) => e['id'])],
      'on': {
        'open': {
          'action': 'mail.opened',
          'params': {
            'thread': {r'$state': '/thread/id'},
          },
        },
      },
    },
    'header': {
      'type': 'Header',
      'props': {
        'place': 'Desktop',
        'trail': ['Mail', 'Inbox'],
        'title': {r'$state': '/thread/subject'},
      },
    },
    'markRead': {
      'type': 'Button',
      'props': {'kind': 'Quiet', 'label': 'Mark as read'},
      'visible': {r'$state': '/thread/unread'},
      'on': {
        'press': {
          'action': 'mail.mark_read',
          'params': {
            'thread': {r'$state': '/thread/id'},
          },
          'optimistic': markReadOperations,
        },
      },
    },
    'markUnread': {
      'type': 'Button',
      'props': {'kind': 'Quiet', 'label': 'Mark as unread'},
      'visible': {r'$state': '/thread/read'},
    },
    'reply': {
      'type': 'TextField',
      'props': {
        'label': 'Reply',
        'value': {r'$bindState': '/draft/text'},
      },
    },
    'send': {
      'type': 'Button',
      'props': {'kind': 'Primary', 'label': 'Send'},
      'on': {
        'press': {
          'action': 'mail.reply',
          'params': {
            'text': {r'$state': '/draft/text'},
          },
        },
      },
    },
    'back': {
      'type': 'Button',
      'props': {'kind': 'Secondary', 'label': 'Back to inbox'},
      'on': {
        'press': {'action': 'back'},
      },
    },
    for (final element in extra ?? const <Map<String, dynamic>>[]) element['id'] as String: element['element'],
  },
};

/// The inbox as the Mail app sends it (apps/mail/src/inbox.rs), with the approved
/// screens' rows.
Map<String, dynamic> appInboxDocument() => {
  'screen': 'mail/inbox',
  'version': 1,
  'catalog': 1,
  'root': 'page',
  'state': {
    'threads': [
      {'sender': 'Mara Lind', 'subject': 'Dinner on Friday?', 'time': '09:41', 'unread': true, 'screen': 'mail/thread/1'},
      {'sender': 'City Library', 'subject': 'Your loan ends in three days', 'time': '08:12', 'unread': true, 'screen': 'mail/thread/2'},
      {'sender': 'Rent Office', 'subject': 'Annual statement', 'time': 'Mon', 'unread': true, 'screen': 'mail/thread/3'},
      {'sender': 'Jonas', 'subject': 'Photos from the weekend', 'time': 'Sun', 'unread': false, 'screen': 'mail/thread/4'},
    ],
  },
  'elements': {
    'page': {
      'type': 'Screen',
      'props': {},
      'children': ['header', 'new_mail', 'threads'],
    },
    'header': {
      'type': 'Header',
      'props': {
        'place': 'App',
        'trail': ['Mail'],
        'title': 'Inbox',
        'note': '3 unread',
      },
    },
    'new_mail': {
      'type': 'Button',
      'props': {'kind': 'Secondary', 'label': 'New mail', 'icon': 'edit', 'disabled': false},
      'on': {
        'press': {
          'action': 'navigate',
          'params': {'screen': 'mail/compose'},
        },
      },
    },
    'threads': {
      'type': 'List',
      'props': {
        'items': {r'$state': '/threads'},
        'template': 'thread',
      },
    },
    'thread': {
      'type': 'MailRow',
      'props': {
        'sender': {r'$item': '/sender'},
        'subject': {r'$item': '/subject'},
        'time': {r'$item': '/time'},
        'unread': {r'$item': '/unread'},
        'selected': false,
      },
      'on': {
        'press': {
          'action': 'navigate',
          'params': {
            'screen': {r'$item': '/screen'},
          },
        },
      },
    },
  },
};

const _approvedThread = [
  ('Mara Lind', 'mara@lind.example', 'to you, Tom, Jonas', '09:41',
      '<p>Hi, shall we have dinner on Friday? I found a place near the harbour that opens at 19:30.</p>'),
  ('Tom Becker', 'tom@becker.example', 'to all', '09:58',
      '<p>I am in. Can we make it 20:00? My train gets in at 19:40.</p>'),
  ('You', 'you@example.org', 'to all', '10:05', '<p>20:00 works for me. Shall I bring the photos from the weekend?</p>'),
  ('Mara Lind', 'mara@lind.example', 'to all', '10:12',
      '<p>20:00 it is. I will book a table for four.<br>The menu is attached &amp; &lt;printed&gt;.</p>'),
];

Map<String, dynamic> _markButton({required bool read}) => {
  'type': 'IconButton',
  'props': {
    'kind': 'Plain',
    'icon': read ? 'mail-unread' : 'mail-read',
    'label': read ? 'Mark as read' : 'Mark as unread',
    'disabled': false,
  },
  'on': {
    'press': {
      'action': 'mail.mark_read',
      'params': {'read': read, 'thread': 1},
      'optimistic': [
        {'op': 'replace', 'path': '/thread/unread', 'value': !read},
        {'op': 'replace', 'path': '/thread/read', 'value': read},
      ],
    },
  },
  'visible': {r'$state': read ? '/thread/unread' : '/thread/read'},
};

/// Thread 1 as the Mail app sends it (apps/mail/src/thread.rs), with the approved
/// screens' mails, read.
Map<String, dynamic> appThreadDocument() => {
  'screen': 'mail/thread/1',
  'version': 1,
  'catalog': 1,
  'root': 'page',
  'state': {
    'thread': {
      'subject': 'Dinner on Friday?',
      'count': '${_approvedThread.length} mails',
      'unread': false,
      'read': true,
      'messages': [
        for (final (sender, address, recipients, time, body) in _approvedThread)
          {
            'sender': sender,
            'address': address,
            'recipients': recipients,
            'time': time,
            'body': body,
            'own': sender == 'You',
          },
      ],
    },
    'drafts': {
      '0': {
        ..._replyDraft,
        'sending': false,
        'typing': {'to': '', 'cc': '', 'bcc': ''},
      },
    },
  },
  'elements': {
    'page': {
      'type': 'Screen',
      'props': {},
      'children': ['header', 'content'],
    },
    'header': {
      'type': 'Header',
      'props': {
        'place': 'Deep',
        'trail': ['Mail', 'Inbox'],
        'title': {r'$state': '/thread/subject'},
      },
    },
    'content': {
      'type': 'Column',
      'props': {'gap': 14},
      'children': ['head', 'mails', 'composer', 'sending'],
    },
    'head': {
      'type': 'Row',
      'props': {'gap': 6},
      'children': ['subject', 'count', 'mark_read', 'mark_unread'],
    },
    'subject': {
      'type': 'Text',
      'props': {
        'text': {r'$state': '/thread/subject'},
        'muted': false,
        'size': 'Title',
      },
    },
    'count': {
      'type': 'Text',
      'props': {
        'text': {r'$state': '/thread/count'},
        'muted': true,
        'size': 'Note',
      },
    },
    'mark_read': _markButton(read: true),
    'mark_unread': _markButton(read: false),
    'mails': {
      'type': 'Column',
      'props': {'gap': 12},
      'children': [for (var index = 0; index < _approvedThread.length; index++) 'mail_$index'],
    },
    for (var index = 0; index < _approvedThread.length; index++)
      'mail_$index': {
        'type': 'Mail',
        'props': {
          for (final field in ['sender', 'address', 'recipients', 'time', 'body', 'own'])
            field: {r'$state': '/thread/messages/$index/$field'},
        },
      },
    'composer': {
      'type': 'Composer',
      'props': {
        'placeholder': 'Reply to Mara Lind',
        'value': {r'$bindState': '/drafts/0/text'},
        'sendLabel': 'Send',
      },
      'on': {
        'submit': sendCall('/drafts/0', clearText: true),
        'replyAll': {
          'action': 'navigate',
          'params': {'screen': 'mail/compose/reply-all/1'},
        },
        'forward': {
          'action': 'navigate',
          'params': {'screen': 'mail/compose/forward/1'},
        },
      },
    },
    'sending': sendingStatus('/drafts/0'),
  },
};

/// The reply the approved thread's composer starts with.
const _replyDraft = {
  'to': [
    {'name': 'Mara Lind', 'address': 'mara@lind.example'},
  ],
  'cc': <Object?>[],
  'bcc': <Object?>[],
  'subject': 'Re: Dinner on Friday?',
  'text': '',
  'in_reply_to': 'menu@lind.example',
  'references': ['dinner@lind.example', 'menu@lind.example'],
};

/// `mail.send` of the draft in [slot], as apps/mail/src/compose.rs writes it.
Map<String, dynamic> sendCall(String slot, {required bool clearText}) => {
  'action': 'mail.send',
  'params': {
    for (final field in ['to', 'cc', 'bcc', 'subject', 'text', 'in_reply_to', 'references'])
      field: {r'$state': '$slot/$field'},
  },
  'optimistic': [
    if (clearText) {'op': 'replace', 'path': '$slot/text', 'value': ''},
    {'op': 'replace', 'path': '$slot/sending', 'value': true},
  ],
  'queueable': true,
};

Map<String, dynamic> sendingStatus(String slot) => {
  'type': 'OutboxStatus',
  'props': {'text': 'Sending…', 'failed': false},
  'visible': {r'$state': '$slot/sending'},
};

/// The compose screen for a new mail as the Mail app sends it (apps/mail/src/compose.rs).
Map<String, dynamic> appComposeDocument() => {
  'screen': 'mail/compose',
  'version': 1,
  'catalog': 1,
  'root': 'page',
  'state': {
    'drafts': {
      '0': {
        'to': <Object?>[],
        'cc': <Object?>[],
        'bcc': <Object?>[],
        'subject': '',
        'text': '',
        'in_reply_to': null,
        'references': <Object?>[],
        'sending': false,
        'typing': {'to': '', 'cc': '', 'bcc': ''},
      },
    },
    'people': [
      {'name': 'Mara Lind', 'address': 'mara@lind.example'},
      {'name': 'Tom Becker', 'address': 'tom@becker.example'},
      {'name': 'Jonas', 'address': 'jonas@example.org'},
      {'name': 'City Library', 'address': 'library@example.org'},
    ],
  },
  'elements': {
    'page': {
      'type': 'Screen',
      'props': {},
      'children': ['header', 'content'],
    },
    'header': {
      'type': 'Header',
      'props': {
        'place': 'Deep',
        'trail': ['Mail', 'Inbox'],
        'title': 'New mail',
      },
    },
    'content': {
      'type': 'Column',
      'props': {'gap': 14},
      'children': ['to', 'cc', 'bcc', 'subject', 'body', 'sending'],
    },
    for (final (field, label) in [('to', 'To'), ('cc', 'Cc'), ('bcc', 'Bcc')])
      field: {
        'type': 'RecipientsField',
        'props': {
          'label': label,
          'recipients': {r'$bindState': '/drafts/0/$field'},
          'value': {r'$bindState': '/drafts/0/typing/$field'},
          'suggestions': {r'$state': '/people'},
        },
      },
    'subject': {
      'type': 'TextField',
      'props': {
        'label': 'Subject',
        'value': {r'$bindState': '/drafts/0/subject'},
        'disabled': false,
      },
    },
    'body': {
      'type': 'Composer',
      'props': {
        'placeholder': 'Write your mail',
        'value': {r'$bindState': '/drafts/0/text'},
        'sendLabel': 'Send',
      },
      'on': {'submit': sendCall('/drafts/0', clearText: false)},
    },
    'sending': sendingStatus('/drafts/0'),
  },
};
