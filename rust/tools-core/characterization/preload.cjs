// Reference-only local transport and clock; no network leaves this process.
const fs = require('node:fs');
const {EventEmitter} = require('node:events');
const input = JSON.parse(fs.readFileSync(process.env.KRDS_CHARACTERIZATION_INPUT, 'utf8'));
const RealDate = Date;
global.Date = class extends RealDate {
  constructor(...args) { super(...(args.length ? args : [input.date || '2026-12-05T00:00:00.000Z'])); }
  static now() { return new RealDate(input.date || '2026-12-05T00:00:00.000Z').valueOf(); }
};
require('node:https').get = (url, options, callback) => {
  const request = new EventEmitter();
  queueMicrotask(() => {
    const mock = input.download || {};
    if (mock.error) { request.emit('error', new Error(mock.error)); return; }
    const response = new EventEmitter();
    response.statusCode = mock.status || 200;
    response.headers = mock.location ? {location: mock.location} : {};
    response.resume = () => {};
    callback(response);
    queueMicrotask(() => {
      if (mock.streamError) { response.emit('error', new Error(mock.streamError)); return; }
      for (const chunk of mock.chunks || [mock.body || '']) response.emit('data', Buffer.from(chunk));
      response.emit('end');
    });
  });
  return request;
};
