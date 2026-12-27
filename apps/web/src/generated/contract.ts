// Generated from design/. Change it there, then run `npm run generate`.

export type Tone = 'plain' | 'secondary' | 'muted' | 'accent' | 'good' | 'near' | 'off';
export type Space = 'none' | 'xs' | 's' | 'm' | 'l' | 'xl';
export type IconName = 'home' | 'sweep' | 'tune' | 'check' | 'octave' | 'client' | 'settings' | 'piano' | 'previous' | 'next' | 'skip' | 'mic' | 'recording' | 'lock' | 'unlock' | 'play' | 'stop' | 'add' | 'share' | 'more' | 'restart' | 'close' | 'down' | 'check_mark' | 'warning' | 'info' | 'methods' | 'plan' | 'move' | 'history' | 'test' | 'selfCheck' | 'present' | 'larger' | 'smaller' | 'whole' | 'gift' | 'account' | 'people' | 'person' | 'calendar' | 'activity' | 'note' | 'edit' | 'money' | 'invoice' | 'estimate' | 'repeat' | 'copy' | 'undo' | 'remind' | 'report' | 'price' | 'discount' | 'payPlan' | 'wallet' | 'shop' | 'preview' | 'open' | 'camera' | 'photo';
export type ScreenId = 'account' | 'activity' | 'addressLists' | 'advanced' | 'card' | 'check' | 'checks' | 'client' | 'clientEdit' | 'clientInfo' | 'clients' | 'due' | 'earnings' | 'estimate' | 'estimates' | 'inspection' | 'invoice' | 'invoiceAdd' | 'invoiceLine' | 'invoicePage' | 'lastTuning' | 'methods' | 'moveStrikes' | 'newPiano' | 'newPianos' | 'news' | 'nudge' | 'octave' | 'part' | 'pastWork' | 'pay' | 'payPart' | 'payPlan' | 'paying' | 'payment' | 'photo' | 'piano' | 'pianoSettings' | 'pianos' | 'pitchRaise' | 'plan' | 'price' | 'prices' | 'recording' | 'refund' | 'reminder' | 'repeat' | 'repeats' | 'report' | 'selfCheck' | 'settings' | 'shop' | 'steps' | 'stiffness' | 'sweep' | 'temperament' | 'testPiano' | 'today' | 'tune' | 'visit';
export type DrawingName = 'meter' | 'trace' | 'beatWave' | 'traceBig' | 'beatWaveBig' | 'stiffness' | 'keyboard' | 'tuneCurve' | 'timeChart' | 'sweepKeyboard' | 'inharmonicity' | 'sweepCurve' | 'checkWave' | 'checkGauge' | 'checkChart' | 'octaveScale' | 'octaveWave' | 'octaveKeys' | 'clientPlot' | 'clientKeyboard' | 'methodCurves' | 'temperamentCurves' | 'raiseCurves' | 'lastTuning' | 'level' | 'waveform' | 'filtered' | 'spectrum' | 'spectrogram' | 'partials' | 'onsets' | 'selfCheckKeyboard' | 'pianoParts' | 'earnings' | 'invoicePage' | 'payCode';
export type RowAlign = 'center' | 'top' | 'baseline';
export type TextStyle = 'title' | 'headline' | 'body' | 'detail' | 'label';
export type TextAlign = 'start' | 'center';
export type ButtonRole = 'primary' | 'secondary' | 'quiet' | 'destructive';
export type ChoiceStyle = 'segmented' | 'menu' | 'list' | 'tiles';
export type TextFieldKind = 'plain' | 'name' | 'phone' | 'email' | 'address' | 'code' | 'search';
export type DrawingHeight = 'strip' | 'short' | 'medium' | 'tall' | 'fill';

export type Row = { id: string; title: string; detail: string; trailing: string; tone: Tone; badge: string; selected: boolean; heading: boolean };
export type Option = { id: string; title: string; detail?: string };
/** The name of a text. What it says in the person's language comes from the core. */
export type Named = { text: string };
export type FixedOption = { id: string; title: Named; detail?: Named };
/** The texts the app itself asks for. */
export type AppText = 'back' | 'close' | 'waiting' | 'done' | 'choose' | 'photo-elsewhere' | 'clear' | 'open' | 'folded' | 'controls' | 'screens' | 'more' | 'larger' | 'smaller' | 'whole' | 'larger-short' | 'smaller-short' | 'graphs' | 'page';

/** Everything the core can show. */
export type LiveState = {
  'app.micOn': boolean;
  'app.micTitle': string;
  'app.micIcon': IconName;
  'app.notice': string;
  'app.hasNotice': boolean;
  'app.testPiano': boolean;
  'today.date': string;
  'today.isWorking': boolean;
  'today.visit': string;
  'today.struck': string;
  'today.pianos': Row[];
  'today.due': Row[];
  'today.unpaid': Row[];
  'today.hasUnpaid': boolean;
  'today.ready': Row[];
  'today.hasReady': boolean;
  'today.lately': Row[];
  'today.hasLately': boolean;
  'pianos.list': Row[];
  'pianos.search': string;
  'pianos.hasMany': boolean;
  'piano.name': string;
  'piano.visit': string;
  'piano.list': Row[];
  'piano.search': string;
  'piano.hasMany': boolean;
  'piano.canGoOn': boolean;
  'piano.newName': string;
  'piano.newPlainLow': string;
  'piano.newPlainLowOptions': Option[];
  'piano.rename': string;
  'piano.a4': number;
  'piano.strings': string;
  'piano.plainLow': string;
  'piano.plainLowOptions': Option[];
  'piano.visitInfo': string;
  'piano.askNewVisit': boolean;
  'piano.wrongPiano': string;
  'piano.hasWrongPiano': boolean;
  'piano.moveIntro': string;
  'piano.moveGroups': Row[];
  'piano.moveTo': string;
  'piano.moveToOptions': Option[];
  'piano.canMove': boolean;
  'clients.none': boolean;
  'clients.has': boolean;
  'clients.search': string;
  'clients.list': Row[];
  'clients.title': string;
  'clients.ways': Row[];
  'clients.note': string;
  'clients.pianos': Row[];
  'clients.visits': Row[];
  'clients.invoices': Row[];
  'clients.estimates': Row[];
  'clients.hasEstimates': boolean;
  'clients.repeats': Row[];
  'clients.hasRepeats': boolean;
  'clients.formTitle': string;
  'clients.isNew': boolean;
  'clients.canAdd': boolean;
  'clients.name': string;
  'clients.phone': string;
  'clients.email': string;
  'clients.address': string;
  'clients.addressRows': Row[];
  'clients.formNote': string;
  'clients.canDelete': boolean;
  'clients.askDelete': boolean;
  'past.asks': boolean;
  'past.text': string;
  'past.problem': string;
  'past.hasProblem': boolean;
  'past.has': boolean;
  'past.summary': string;
  'past.more': string;
  'past.hasMore': boolean;
  'past.rows': Row[];
  'past.trouble': Row[];
  'past.hasTrouble': boolean;
  'past.canAdd': boolean;
  'past.add': string;
  'past.done': string;
  'past.hasDone': boolean;
  'past.before': Row[];
  'past.hasBefore': boolean;
  'past.askUndo': boolean;
  'past.undo': string;
  'card.title': string;
  'card.subtitle': string;
  'card.due': string;
  'card.startTitle': string;
  'card.visitTitle': string;
  'card.canLook': boolean;
  'card.client': string;
  'card.clientOptions': Option[];
  'card.newClient': string;
  'card.hasClient': boolean;
  'card.maker': string;
  'card.serial': string;
  'card.year': string;
  'card.place': string;
  'card.every': string;
  'card.everyOptions': Option[];
  'card.tunedBefore': string;
  'card.next': string;
  'card.hasPhotos': boolean;
  'card.photos': Row[];
  'card.visits': Row[];
  'service.title': string;
  'service.subtitle': string;
  'service.summary': string;
  'service.struck': string;
  'service.tuneTitle': string;
  'service.canTune': boolean;
  'service.client': string;
  'service.hasClient': boolean;
  'service.note': string;
  'service.tuned': boolean;
  'service.photos': Row[];
  'service.invoiced': boolean;
  'service.notInvoiced': boolean;
  'service.estimates': Row[];
  'service.hasEstimates': boolean;
  'service.canPay': boolean;
  'service.invoice': Row[];
  'invoice.title': string;
  'invoice.subtitle': string;
  'invoice.client': string;
  'invoice.clientOptions': Option[];
  'invoice.nameless': boolean;
  'invoice.big': string;
  'invoice.bigTitle': string;
  'invoice.standing': string;
  'invoice.tone': Tone;
  'invoice.isChanged': boolean;
  'invoice.lines': Row[];
  'invoice.sums': Row[];
  'invoice.hasSums': boolean;
  'invoice.plan': Row[];
  'invoice.hasPlan': boolean;
  'invoice.noPlan': boolean;
  'invoice.planDetail': string;
  'invoice.canRepeat': boolean;
  'invoice.repeatTitle': string;
  'invoice.hasPaid': boolean;
  'invoice.payments': Row[];
  'invoice.canEdit': boolean;
  'invoice.canShare': boolean;
  'invoice.shareTitle': string;
  'invoice.canPay': boolean;
  'invoice.canRemind': boolean;
  'invoice.pageTitle': string;
  'invoice.number': string;
  'invoice.on': string;
  'invoice.due': string;
  'invoice.note': string;
  'invoice.canDelete': boolean;
  'invoice.canCancel': boolean;
  'invoice.askDelete': boolean;
  'invoice.askCancel': boolean;
  'invoice.isCancelled': boolean;
  'items.title': string;
  'items.search': string;
  'items.hasMany': boolean;
  'items.list': Row[];
  'items.canTakeOff': boolean;
  'line.title': string;
  'line.isItem': boolean;
  'line.isOff': boolean;
  'line.text': string;
  'line.count': number;
  'line.each': number;
  'line.amount': string;
  'line.unit': string;
  'line.step': number;
  'line.hasTax': boolean;
  'line.taxed': boolean;
  'line.offKind': string;
  'line.offPercent': boolean;
  'line.offFixed': boolean;
  'line.offRate': number;
  'line.offAmount': number;
  'line.canKeep': boolean;
  'payPlan.total': string;
  'payPlan.kind': string;
  'payPlan.kindOptions': Option[];
  'payPlan.hasParts': boolean;
  'payPlan.parts': Row[];
  'payPlan.canAdd': boolean;
  'payPlan.isEstimate': boolean;
  'payPlan.isOver': boolean;
  'payPart.title': string;
  'payPart.comesTo': string;
  'payPart.isRest': boolean;
  'payPart.isOwn': boolean;
  'payPart.kind': string;
  'payPart.percent': boolean;
  'payPart.fixed': boolean;
  'payPart.rate': number;
  'payPart.amount': number;
  'payPart.unit': string;
  'payPart.step': number;
  'payPart.due': string;
  'estimates.none': boolean;
  'estimates.has': boolean;
  'estimates.summary': string;
  'estimates.hasMany': boolean;
  'estimates.search': string;
  'estimates.open': Row[];
  'estimates.over': Row[];
  'estimates.hasOver': boolean;
  'estimate.title': string;
  'estimate.total': string;
  'estimate.standing': string;
  'estimate.tone': Tone;
  'estimate.until': string;
  'estimate.isChanged': boolean;
  'estimate.canEdit': boolean;
  'estimate.canSend': boolean;
  'estimate.canSendAgain': boolean;
  'estimate.canAccept': boolean;
  'estimate.canAcceptEarly': boolean;
  'estimate.canDecline': boolean;
  'estimate.canReopen': boolean;
  'estimate.canInvoice': boolean;
  'estimate.isInvoiced': boolean;
  'estimate.invoice': string;
  'estimate.canDelete': boolean;
  'estimate.askDelete': boolean;
  'repeats.none': boolean;
  'repeats.has': boolean;
  'repeats.summary': string;
  'repeats.list': Row[];
  'repeats.ready': Row[];
  'repeats.hasReady': boolean;
  'repeat.total': string;
  'repeat.standing': string;
  'repeat.tone': Tone;
  'repeat.every': string;
  'repeat.everyOptions': Option[];
  'repeat.next': string;
  'repeat.until': string;
  'repeat.isReady': boolean;
  'repeat.canMakeEarly': boolean;
  'repeat.isStopped': boolean;
  'repeat.canStop': boolean;
  'repeat.made': Row[];
  'repeat.hasMade': boolean;
  'repeat.canDelete': boolean;
  'repeat.askDelete': boolean;
  'nudge.title': string;
  'nudge.subtitle': string;
  'nudge.text': string;
  'nudge.letter': string;
  'nudge.ways': Row[];
  'pay.subtitle': string;
  'pay.unit': string;
  'pay.step': number;
  'pay.total': string;
  'pay.totalDetail': string;
  'pay.isOpen': boolean;
  'pay.isPart': boolean;
  'pay.isQuick': boolean;
  'pay.item': string;
  'pay.itemOptions': Option[];
  'pay.hasPrice': boolean;
  'pay.price': number;
  'pay.client': string;
  'pay.clientOptions': Option[];
  'pay.hasOpenInvoices': boolean;
  'pay.openInvoices': Row[];
  'pay.amount': number;
  'pay.rest': string;
  'pay.hasTips': boolean;
  'pay.tip': string;
  'pay.tipOptions': Option[];
  'pay.hasOwnTip': boolean;
  'pay.ownTip': number;
  'pay.canPickWay': boolean;
  'pay.how': string;
  'pay.howOptions': Option[];
  'pay.hasCash': boolean;
  'pay.given': string;
  'pay.givenOptions': Option[];
  'pay.hasOwnGiven': boolean;
  'pay.ownGiven': number;
  'pay.hasChange': boolean;
  'pay.change': string;
  'pay.hasCode': boolean;
  'pay.codeTitle': string;
  'pay.needsVenmo': boolean;
  'pay.hasNote': boolean;
  'pay.note': string;
  'pay.canDone': boolean;
  'pay.doneTitle': string;
  'pay.isDone': boolean;
  'pay.doneWord': string;
  'pay.doneText': string;
  'payment.title': string;
  'payment.isIn': boolean;
  'payment.isBack': boolean;
  'payment.amount': number;
  'payment.tip': number;
  'payment.fee': number;
  'payment.unit': string;
  'payment.step': number;
  'payment.how': string;
  'payment.howOptions': Option[];
  'payment.on': string;
  'payment.note': string;
  'payment.canGiveBack': boolean;
  'refund.amount': number;
  'refund.unit': string;
  'refund.step': number;
  'refund.how': string;
  'refund.howOptions': Option[];
  'refund.note': string;
  'refund.most': string;
  'refund.canDone': boolean;
  'refund.doneTitle': string;
  'earnings.summary': string;
  'earnings.none': boolean;
  'earnings.has': boolean;
  'earnings.month': string;
  'earnings.yearTitle': string;
  'earnings.year': string;
  'earnings.owed': string;
  'earnings.owedDetail': string;
  'earnings.owedTone': Tone;
  'earnings.show': string;
  'earnings.hasMany': boolean;
  'earnings.search': string;
  'earnings.list': Row[];
  'earnings.empty': string;
  'earnings.ready': Row[];
  'earnings.hasReady': boolean;
  'earnings.canRemind': boolean;
  'earnings.remind': boolean;
  'earnings.refused': boolean;
  'report.period': string;
  'report.periodOptions': Option[];
  'report.taken': string;
  'report.before': string;
  'report.sums': Row[];
  'report.ways': Row[];
  'report.items': Row[];
  'report.invoiced': string;
  'report.hasItems': boolean;
  'report.canExport': boolean;
  'shop.name': string;
  'shop.address': string;
  'shop.addressRows': Row[];
  'shop.phone': string;
  'shop.email': string;
  'shop.taxNumber': string;
  'shop.tax': string;
  'shop.taxRate': number;
  'shop.hasTax': boolean;
  'shop.terms': string;
  'shop.termsOptions': Option[];
  'shop.howToPay': string;
  'shop.paying': string;
  'shop.canVenmo': boolean;
  'shop.venmo': string;
  'shop.venmoWrong': boolean;
  'shop.hasVenmo': boolean;
  'shop.venmoBusiness': boolean;
  'shop.tips': string;
  'shop.tipsOptions': Option[];
  'shop.currency': string;
  'shop.currencyOptions': Option[];
  'shop.prices': Row[];
  'shop.pricesDetail': string;
  'shop.priceName': string;
  'shop.priceAmount': number;
  'shop.priceUnit': string;
  'shop.priceStep': number;
  'shop.priceTaxed': boolean;
  'shop.priceUsual': boolean;
  'inspection.summary': string;
  'inspection.finish': string;
  'inspection.canFinish': boolean;
  'inspection.hasMeasured': boolean;
  'inspection.notMeasured': boolean;
  'inspection.measured': Row[];
  'inspection.parts': Row[];
  'part.title': string;
  'part.subtitle': string;
  'part.how': string;
  'part.howOptions': Option[];
  'part.against': string;
  'part.hasAgainst': boolean;
  'part.note': string;
  'part.photos': Row[];
  'photo.camera': boolean;
  'photo.trouble': string;
  'photo.hasTrouble': boolean;
  'photo.title': string;
  'photo.subtitle': string;
  'photo.one': Row[];
  'photo.note': string;
  'photo.part': string;
  'photo.partOptions': Option[];
  'photo.askDelete': boolean;
  'due.summary': string;
  'due.none': boolean;
  'due.has': boolean;
  'due.list': Row[];
  'due.soon': Row[];
  'due.canRemind': boolean;
  'due.remind': boolean;
  'due.refused': boolean;
  'due.usual': string;
  'due.usualOptions': Option[];
  'due.title': string;
  'due.subtitle': string;
  'due.text': string;
  'due.letter': string;
  'due.ways': Row[];
  'due.laterOptions': Option[];
  'due.later': string;
  'activity.title': string;
  'activity.list': Row[];
  'tune.word': string;
  'tune.why': string;
  'tune.tone': Tone;
  'tune.strong': boolean;
  'tune.progress': number;
  'tune.letter': string;
  'tune.accidental': string;
  'tune.octave': string;
  'tune.noteTone': Tone;
  'tune.cents': string;
  'tune.centsTone': Tone;
  'tune.centsDetail': string;
  'tune.following': boolean;
  'tune.unison': string;
  'tune.unisonTone': Tone;
  'tune.target': string;
  'tune.ring': string;
  'tune.wave': string;
  'tune.waveDetail': string;
  'tune.isTrace': boolean;
  'tune.isBeats': boolean;
  'tune.locked': boolean;
  'tune.lockTitle': string;
  'tune.lockIcon': IconName;
  'tune.keysSummary': string;
  'tune.graph': string;
  'tune.graphBig': boolean;
  'tune.graphZoomed': string;
  'tune.curveDetail': string;
  'tune.keyDetail': string;
  'tune.timeDetail': string;
  'tune.spectrumDetail': string;
  'tune.partialsDetail': string;
  'tune.stiffnessDetail': string;
  'tune.soundDetail': string;
  'tune.filteredDetail': string;
  'tune.risesDetail': string;
  'tune.decisionsDetail': string;
  'tune.traceDetail': string;
  'tune.beatsDetail': string;
  'tune.history': Row[];
  'tune.banner': string;
  'tune.bannerButton': string;
  'tune.bannerTone': Tone;
  'tune.hasBanner': boolean;
  'tune.needsSweep': boolean;
  'tune.isOpen': boolean;
  'tune.sweepWhy': string;
  'tune.sweepButton': string;
  'tune.checkTitle': string;
  'tune.hasCheck': boolean;
  'tune.step': string;
  'tune.hasStep': boolean;
  'tune.decisions': Row[];
  'sweep.pass': string;
  'sweep.count': string;
  'sweep.time': string;
  'sweep.perKey': string;
  'sweep.key': string;
  'sweep.keyState': string;
  'sweep.keyTone': Tone;
  'sweep.partials': string;
  'sweep.stiffness': string;
  'sweep.fit': string;
  'sweep.tries': string;
  'sweep.message': string;
  'sweep.messageTone': Tone;
  'sweep.stiffnessTitle': string;
  'sweep.curveTitle': string;
  'sweep.curveState': string;
  'sweep.curveTone': Tone;
  'sweep.locked': boolean;
  'sweep.unlocked': boolean;
  'sweep.canLock': boolean;
  'sweep.hasWeak': boolean;
  'check.key': string;
  'check.keyDetail': string;
  'check.intervals': Option[];
  'check.interval': string;
  'check.title': string;
  'check.expected': string;
  'check.heard': string;
  'check.heardTone': Tone;
  'check.sure': string;
  'check.verdict': string;
  'check.verdictTone': Tone;
  'check.offBy': number;
  'check.offByShown': string;
  'check.saved': Row[];
  'octave.name': string;
  'octave.width': string;
  'octave.widthTone': Tone;
  'octave.widthDetail': string;
  'octave.stage': string;
  'octave.stageTone': Tone;
  'octave.verdict': string;
  'octave.pairs': Row[];
  'octave.guide': Row[];
  'octave.has': boolean;
  'octave.none': boolean;
  'octave.log': Row[];
  'octave.testKey': string;
  'octave.testWidth': number;
  'octave.testWidthShown': string;
  'client.title': string;
  'client.subtitle': string;
  'client.visit': string;
  'client.visits': Option[];
  'client.view': string;
  'client.presenting': boolean;
  'client.working': boolean;
  'client.averageTitle': string;
  'client.average': string;
  'client.averageDetail': string;
  'client.within': string;
  'client.withinDetail': string;
  'client.clean': string;
  'client.cleanDetail': string;
  'client.has': boolean;
  'client.none': boolean;
  'client.playing': string;
  'client.playTitle': string;
  'client.playIcon': IconName;
  'client.selfTitle': string;
  'client.selfProgress': string;
  'client.selfKey': string;
  'client.selfWhere': string;
  'client.selfMessage': string;
  'client.selfTone': Tone;
  'client.selfRunning': boolean;
  'client.selfDone': boolean;
  'client.selfResults': Row[];
  'client.selfCanSend': boolean;
  'methods.curve': string;
  'methods.curveOptions': Option[];
  'methods.curveText': string;
  'methods.keyboardFit': string;
  'methods.keyboardFitOptions': Option[];
  'methods.keyboardFitText': string;
  'methods.stringFit': string;
  'methods.stringFitOptions': Option[];
  'methods.stringFitText': string;
  'methods.showSweep': boolean;
  'methods.hasSweep': boolean;
  'methods.sweepDetail': string;
  'methods.curveName': string;
  'methods.changed': boolean;
  'plan.temperament': string;
  'plan.temperamentOptions': Option[];
  'plan.temperamentName': string;
  'plan.temperamentText': string;
  'plan.temperamentGraph': string;
  'plan.temperamentCents': string;
  'plan.raise': string;
  'plan.raiseOptions': Option[];
  'plan.raiseName': string;
  'plan.raiseText': string;
  'plan.raiseGraph': string;
  'plan.raiseOn': boolean;
  'plan.cap': string;
  'plan.kind': string;
  'plan.raiseWarning': string;
  'plan.hasRaiseWarning': boolean;
  'plan.order': string;
  'plan.orderOptions': Option[];
  'plan.orderText': string;
  'plan.changed': boolean;
  'steps.title': string;
  'steps.list': Row[];
  'last.headline': string;
  'last.summary': string;
  'last.has': boolean;
  'last.none': boolean;
  'last.methods': Row[];
  'settings.a4': number;
  'settings.curve': string;
  'settings.temperament': string;
  'settings.temperamentOptions': Option[];
  'settings.theme': string;
  'settings.language': string;
  'settings.languageOptions': Option[];
  'settings.hasLanguages': boolean;
  'settings.keyNames': string;
  'settings.keyNamesOptions': Option[];
  'settings.newDetector': boolean;
  'settings.newPianos': string;
  'settings.storage': string;
  'settings.version': string;
  'settings.screens': string;
  'settings.server': string;
  'settings.accountTitle': string;
  'settings.accountText': string;
  'settings.signedIn': boolean;
  'settings.signedOut': boolean;
  'settings.canSignIn': boolean;
  'settings.canSync': boolean;
  'settings.files': string;
  'settings.mobileData': boolean;
  'settings.asksMobileData': boolean;
  'settings.filesOnly': boolean;
  'test.key': string;
  'test.keyOptions': Option[];
  'test.strings': string;
  'test.off': number;
  'test.offShown': string;
  'test.spread': number;
  'test.spreadShown': string;
  'recording.session': string;
  'recording.condition': string;
  'recording.parts': Row[];
  'recording.total': string;
  'recording.running': boolean;
  'recording.idle': boolean;
  'recording.big': string;
  'recording.how': string;
  'recording.progress': string;
  'recording.message': string;
  'recording.messageTone': Tone;
  'recording.needsReady': boolean;
  'recording.needsDone': boolean;
  'news.unread': boolean;
  'news.list': Row[];
  'areas.list': Row[];
};
export type StateKey = keyof LiveState;
export type Bind = { state: StateKey; not?: boolean };
export type Wording = Bind | Named;

export type ActionName = 'app.open' | 'app.close' | 'app.tab' | 'app.leave' | 'app.toggleMic' | 'app.showWrongPiano' | 'app.clearNotice' | 'news.toggle' | 'today.goOn' | 'today.openVisit' | 'pianos.setSearch' | 'piano.open' | 'piano.setNewName' | 'piano.setNewPlainLow' | 'piano.add' | 'piano.setName' | 'piano.setPlainLow' | 'piano.setA4' | 'piano.export' | 'piano.askNewVisit' | 'piano.cancelNewVisit' | 'piano.startVisit' | 'piano.toggleMoveGroup' | 'piano.setMoveTo' | 'piano.move' | 'piano.setSearch' | 'piano.goOn' | 'piano.keepStrikes' | 'clients.setSearch' | 'clients.open' | 'clients.new' | 'clients.newForPiano' | 'clients.edit' | 'clients.setName' | 'clients.setPhone' | 'clients.setEmail' | 'clients.setAddress' | 'clients.pickAddress' | 'clients.setNote' | 'clients.add' | 'clients.askDelete' | 'clients.keep' | 'clients.delete' | 'clients.reach' | 'clients.addPiano' | 'past.setText' | 'past.pickFile' | 'past.change' | 'past.add' | 'past.askUndo' | 'past.undo' | 'past.keep' | 'card.open' | 'card.start' | 'card.visit' | 'card.look' | 'card.openSelfCheck' | 'card.setClient' | 'card.setNewClient' | 'card.openClient' | 'card.setMaker' | 'card.setSerial' | 'card.setYear' | 'card.setPlace' | 'card.setEvery' | 'card.setTunedBefore' | 'card.setNext' | 'service.open' | 'service.tune' | 'service.openClient' | 'service.setNote' | 'service.setTuned' | 'inspection.pick' | 'inspection.open' | 'inspection.restFine' | 'part.setHow' | 'part.setNote' | 'photo.take' | 'photo.choose' | 'photo.open' | 'photo.setNote' | 'photo.setPart' | 'photo.askDelete' | 'photo.keep' | 'photo.delete' | 'invoice.ofVisit' | 'invoice.ofClient' | 'invoice.ofNobody' | 'invoice.open' | 'invoice.copy' | 'invoice.add' | 'invoice.addOwn' | 'invoice.addOff' | 'invoice.openLine' | 'invoice.share' | 'invoice.turnPage' | 'invoice.openPayment' | 'invoice.setClient' | 'invoice.setNumber' | 'invoice.setOn' | 'invoice.setDue' | 'invoice.setNote' | 'invoice.askDelete' | 'invoice.askCancel' | 'invoice.keep' | 'invoice.delete' | 'invoice.cancel' | 'invoice.restore' | 'invoice.repeat' | 'payPlan.setKind' | 'payPlan.openPart' | 'payPlan.add' | 'payPart.setKind' | 'payPart.setRate' | 'payPart.setAmount' | 'payPart.setDue' | 'payPart.remove' | 'estimate.ofNobody' | 'estimate.ofClient' | 'estimate.ofVisit' | 'estimate.open' | 'estimate.share' | 'estimate.accept' | 'estimate.decline' | 'estimate.reopen' | 'estimate.invoice' | 'estimate.setUntil' | 'estimate.copy' | 'estimates.setSearch' | 'repeat.new' | 'repeat.open' | 'repeat.make' | 'repeat.makeThis' | 'repeat.skip' | 'repeat.stop' | 'repeat.goOn' | 'repeat.setEvery' | 'repeat.setNext' | 'repeat.setUntil' | 'repeat.openMade' | 'items.setSearch' | 'line.setText' | 'line.setCount' | 'line.setEach' | 'line.setTaxed' | 'line.setOffKind' | 'line.setOffRate' | 'line.setOffAmount' | 'line.keep' | 'line.remove' | 'nudge.open' | 'nudge.setLetter' | 'nudge.send' | 'nudge.share' | 'pay.open' | 'pay.ofVisit' | 'pay.quick' | 'pay.for' | 'pay.setItem' | 'pay.setPrice' | 'pay.setClient' | 'pay.setAmount' | 'pay.setTip' | 'pay.setOwnTip' | 'pay.setHow' | 'pay.setGiven' | 'pay.setOwnGiven' | 'pay.setNote' | 'pay.sendLink' | 'pay.done' | 'pay.undo' | 'pay.close' | 'payment.setAmount' | 'payment.setTip' | 'payment.setFee' | 'payment.setHow' | 'payment.setOn' | 'payment.setNote' | 'payment.remove' | 'refund.open' | 'refund.setAmount' | 'refund.setHow' | 'refund.setNote' | 'refund.done' | 'earnings.show' | 'earnings.setSearch' | 'earnings.pickMonth' | 'earnings.setRemind' | 'report.setPeriod' | 'report.export' | 'shop.setName' | 'shop.setAddress' | 'shop.pickAddress' | 'areas.toggle' | 'shop.setPhone' | 'shop.setEmail' | 'shop.setTaxNumber' | 'shop.setTax' | 'shop.setTaxRate' | 'shop.setTerms' | 'shop.setHowToPay' | 'shop.setCurrency' | 'shop.setVenmo' | 'shop.setVenmoBusiness' | 'shop.tryVenmo' | 'shop.setTips' | 'shop.openPrice' | 'shop.addPrice' | 'price.setName' | 'price.setAmount' | 'price.setTaxed' | 'price.setUsual' | 'price.remove' | 'due.open' | 'due.setLetter' | 'due.send' | 'due.later' | 'due.openCard' | 'due.setUsual' | 'due.setRemind' | 'activity.ofClient' | 'tune.step' | 'tune.toggleLock' | 'tune.stopFollowing' | 'tune.setWave' | 'tune.skipSweep' | 'tune.sweepFirst' | 'tune.check' | 'tune.pickKey' | 'tune.slideKey' | 'tune.playStrike' | 'tune.banner' | 'tune.nextStep' | 'tune.previousStep' | 'tune.showGraph' | 'tune.sizeGraph' | 'tune.tapGraph' | 'tune.zoomGraph' | 'tune.wholeGraph' | 'sweep.setPass' | 'sweep.pickKey' | 'sweep.slideKey' | 'sweep.restart' | 'sweep.redoWeak' | 'sweep.skip' | 'sweep.lockCurve' | 'sweep.unlockCurve' | 'check.step' | 'check.pickKey' | 'check.slideKey' | 'check.setInterval' | 'check.setOffBy' | 'check.strike' | 'check.play' | 'octave.setTestKey' | 'octave.setTestWidth' | 'octave.strike' | 'client.setVisit' | 'client.setView' | 'client.present' | 'client.stopPresenting' | 'client.pickKey' | 'client.pickPlot' | 'client.playAll' | 'client.startSelfCheck' | 'client.stopSelfCheck' | 'client.skipKey' | 'client.sendSelfCheck' | 'methods.setCurve' | 'methods.setShowSweep' | 'methods.setKeyboardFit' | 'methods.setStringFit' | 'methods.reset' | 'plan.setTemperament' | 'plan.setRaise' | 'plan.setCap' | 'plan.setKind' | 'plan.setOrder' | 'plan.reset' | 'steps.go' | 'settings.setA4' | 'settings.setCurve' | 'settings.setTemperament' | 'settings.setTheme' | 'settings.setLanguage' | 'settings.setKeyNames' | 'settings.setTestPiano' | 'settings.setNewDetector' | 'settings.setMobileData' | 'settings.setServer' | 'settings.signIn' | 'settings.signOut' | 'settings.sync' | 'test.setKey' | 'test.setStrings' | 'test.setOff' | 'test.setSpread' | 'test.strike' | 'test.closer' | 'test.next' | 'test.noise' | 'test.stop' | 'recording.setCondition' | 'recording.newSession' | 'recording.start' | 'recording.pause' | 'recording.ready' | 'recording.done' | 'recording.skip' | 'recording.export';
export type ActionCall = { do: ActionName; [argument: string]: unknown };

type Base = { id: string; visible?: Bind; grow?: number; yields?: number };
/** Children side by side. */
export type RowNode = Base & { type: 'row'; gap?: Space; align?: RowAlign; wrap?: Bind | boolean; children: ScreenNode[] };
/** Two parts: side by side where the window is wide or short, one above the other where it is narrow. */
export type SplitNode = Base & { type: 'split'; share?: Bind | number; first: ScreenNode[]; second: ScreenNode[] };
/** A surface with an optional heading. */
export type PanelNode = Base & { type: 'panel'; title?: Wording; detail?: Wording; children: ScreenNode[] };
/** A group in a form or settings page, drawn as the platform's own grouped list. */
export type SectionNode = Base & { type: 'section'; title?: Wording; footer?: Wording; children: ScreenNode[] };
/** Words. */
export type TextNode = Base & { type: 'text'; text: Wording; style?: TextStyle; tone?: Bind | Tone; align?: TextAlign };
/** A small label over a value. An empty value is drawn as a light, muted dash: nothing read yet. The one `large` value of a screen stands in the middle, for what the screen is about; its tone colours the detail. */
export type StatNode = Base & { type: 'stat'; label: Wording; value: Wording; detail?: Wording; tone?: Bind | Tone; large?: Bind | boolean };
/** A short word that marks a state. */
export type BadgeNode = Base & { type: 'badge'; text: Wording; tone?: Bind | Tone };
/** Something to know now, with at most one thing to do about it. */
export type BannerNode = Base & { type: 'banner'; text: Wording; tone?: Bind | Tone; button?: Wording; action?: ActionCall };
/** What a place says when there is nothing in it yet. */
export type EmptyNode = Base & { type: 'empty'; icon: Bind | IconName; title: Wording; text?: Wording };
/** Does one thing. With `iconOnly` the title is only read aloud; toolbar buttons with an icon always are. A `dot` on an icon says that something waits behind it. */
export type ButtonNode = Base & { type: 'button'; title: Wording; icon?: Bind | IconName; role?: ButtonRole; action: ActionCall; enabled?: Bind | boolean; active?: Bind | boolean; fill?: Bind | boolean; iconOnly?: Bind | boolean; dot?: Bind | boolean };
/** Pick one. `segmented` for two to five short words, `menu` for more, `list` where each option needs explaining, `tiles` for a few to hit without looking for them, side by side with an amount under each. */
export type ChoiceNode = Base & { type: 'choice'; title?: Wording; value: Bind; options: Bind | FixedOption[]; style?: ChoiceStyle; action: ActionCall };
/** On or off. */
export type ToggleNode = Base & { type: 'toggle'; title: Wording; detail?: Wording; value: Bind; action: ActionCall };
/** A number by feel. */
export type SliderNode = Base & { type: 'slider'; title: Wording; value: Bind; shown: Wording; min: Bind | number; max: Bind | number; step: Bind | number; action: ActionCall };
/** A number by typing. */
export type NumberFieldNode = Base & { type: 'numberField'; title: Wording; value: Bind; unit?: Wording; min: Bind | number; max: Bind | number; step: Bind | number; action: ActionCall };
/** A line of words. `long` ones have room for several lines and grow with what is typed. `kind` says what is typed, for the keyboard and for what the device can fill in; `search` narrows what is listed below it. While something is typed in it, `rows` stand right under it, for what it may become; tapping one does `pick` with that row and is done typing. */
export type TextFieldNode = Base & { type: 'textField'; title: Wording; placeholder?: Wording; value: Bind; long?: Bind | boolean; kind?: TextFieldKind; action: ActionCall; rows?: Bind; pick?: ActionCall };
/** A day, picked from the platform's own calendar. The value is written 2026-12-27, or is empty for none; `action` gets it the same way. */
export type DateFieldNode = Base & { type: 'dateField'; title: Wording; value: Bind; empty: Wording; action: ActionCall };
/** A row that opens another screen. */
export type LinkNode = Base & { type: 'link'; title: Wording; detail?: Wording; icon?: Bind | IconName; opens: ScreenId };
/** Rows from live state. Tapping a row does `action` with that row. A row's tone colours its trailing words, or its title when it has none. */
export type ListNode = Base & { type: 'list'; items: Bind; action?: ActionCall; empty?: Wording };
/** Rows from live state in groups that open and close. A row that is a `heading` begins a group; it is `selected` while the group is open, and tapping it does `action` with that row. Any other row stands under the heading before it, and its badge is a small heading over it and the rows after it. */
export type GroupedListNode = Base & { type: 'groupedList'; items: Bind; action: ActionCall; empty?: Wording };
/** Photos from live state, each a row whose id is the photo's. The app shows the picture it keeps under image/ and that id, with the row's title under it. Tapping one does `action` with that row. With `large` each one takes the whole width, and nothing is under it. */
export type PhotosNode = Base & { type: 'photos'; items: Bind; large?: Bind | boolean; action?: ActionCall; empty?: Wording };
/** What the tuner is doing now, with a ring that fills while it measures. */
export type StatusNode = Base & { type: 'status'; word: Bind; detail: Bind; tone: Bind; progress: Bind; strong: Bind };
/** The big note and how many cents it is off. An empty letter or cents is drawn as a light, muted dash: nothing read yet. */
export type ReadingNode = Base & { type: 'reading'; letter: Bind; accidental: Bind; octave: Bind; noteTone: Bind; cents: Bind; centsTone: Bind; detail: Bind };
/** Graphs to swipe through, under a row of their names that slides along and can be tapped. As many show at once as the room takes: one on a phone, more on a tablet or a desk. Each has its name, what it says now, and a button to make it larger. When `big`, one graph fills this place, swiping goes on to the next, and every part of the same column that `yields` steps aside. While one is zoomed in (`zoomed` names it), a drag moves the picture instead of turning the page, and a button shows it whole. */
export type GraphsNode = Base & { type: 'graphs'; value: Bind; big: Bind; zoomed: Bind; show: ActionCall; size: ActionCall; whole: ActionCall; children: ScreenNode[] };
/** One of the `graphs`: a drawing or a list. */
export type GraphNode = Base & { type: 'graph'; name: string; title: Wording; detail?: Wording; children: ScreenNode[] };
/** A picture the core draws, line by line, so it is the same picture in every app. `action` gets where it was tapped (x, y). With `slide`, `action` is done as soon as a finger lands, and `slide` whenever it moves on, also when it has left the picture above or below, with where it is from left to right (x): so something small can be picked with a whole finger. With `zoom`, a pinch or the wheel does that action with how much closer (by), around where (x, y), and how far it was dragged (dx, dy), all as shares of its size; the core draws it again closer up. */
export type DrawingNode = Base & { type: 'drawing'; name: DrawingName; label: Wording; height?: DrawingHeight; action?: ActionCall; slide?: ActionCall; zoom?: ActionCall };
export type ScreenNode = RowNode | SplitNode | PanelNode | SectionNode | TextNode | StatNode | BadgeNode | BannerNode | EmptyNode | ButtonNode | ChoiceNode | ToggleNode | SliderNode | NumberFieldNode | TextFieldNode | DateFieldNode | LinkNode | ListNode | GroupedListNode | PhotosNode | StatusNode | ReadingNode | GraphsNode | GraphNode | DrawingNode;
export type NodeType = ScreenNode['type'];

export type Screen = {
  id: ScreenId; title: Wording; subtitle?: Wording; titleOpens?: ScreenId; layout: 'fixed' | 'scroll' | 'form'; live: boolean; opensAs: 'tab' | 'page' | 'sheet' | 'halfSheet';
  toolbar: ButtonNode[]; bar: ScreenNode[]; top: ScreenNode[]; body: ScreenNode[];
};
/** A part of the app with tabs of its own, and the button that leads out of it again. */
export type Area = { id: string; leave?: ButtonNode; tabs: { screen: ScreenId; title: Named; icon: IconName }[] };
/** Every screen, as the app came with them. */
export type Pack = { fits: string; app: { start: ScreenId; areas: Area[] }; screens: Screen[] };

/** What a property is when a screen leaves it out. */
export const defaults = {
  "row": {
    "gap": "s",
    "align": "center",
    "wrap": false
  },
  "split": {
    "share": 0.5
  },
  "text": {
    "style": "body",
    "tone": "plain",
    "align": "start"
  },
  "stat": {
    "tone": "plain",
    "large": false
  },
  "badge": {
    "tone": "plain"
  },
  "banner": {
    "tone": "accent"
  },
  "button": {
    "role": "secondary",
    "enabled": true,
    "active": false,
    "fill": false,
    "iconOnly": false,
    "dot": false
  },
  "choice": {
    "style": "menu"
  },
  "textField": {
    "long": false,
    "kind": "plain"
  },
  "photos": {
    "large": false
  },
  "drawing": {
    "height": "medium"
  }
} as const;

/** lucide icon names. */
export const icons: Record<IconName, string> = {"home":"house","sweep":"piano-keys","tune":"tuning-fork","check":"ear","octave":"move-horizontal","client":"contact","settings":"settings","piano":"piano","previous":"chevron-left","next":"chevron-right","skip":"skip-forward","mic":"mic","recording":"audio-lines","lock":"lock","unlock":"lock-open","play":"play","stop":"square","add":"plus","share":"share","more":"ellipsis","restart":"rotate-ccw","close":"x","down":"chevron-down","check_mark":"check","warning":"triangle-alert","info":"info","methods":"tuning-curve","plan":"list-checks","move":"move-on","history":"history","test":"circle-play","selfCheck":"stethoscope","present":"presentation","larger":"maximize-2","smaller":"minimize-2","whole":"zoom-out","gift":"gift","account":"circle-user","people":"users","person":"user","calendar":"calendar-days","activity":"clipboard-list","note":"notebook-pen","edit":"pencil","money":"banknote","invoice":"receipt-text","estimate":"file-pen-line","repeat":"repeat","copy":"copy","undo":"undo-2","remind":"bell","report":"chart-column","price":"tag","discount":"percent","payPlan":"calendar-clock","wallet":"wallet","shop":"store","preview":"eye","open":"external-link","camera":"camera","photo":"images"};
/** Order matters: drawings from the core name colours by position. */
export const colorNames = ["background","surface","surfaceSunken","line","text","textSecondary","textMuted","accent","onAccent","good","near","off","inverse","scrim","onInverse","heat0","heat1","heat2","heat3","heat4","paper","print"] as const;
export const typeNames = ["note","reading","amount","title","headline","value","body","detail","label","chart"] as const;
