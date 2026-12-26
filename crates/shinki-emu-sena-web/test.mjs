import assert from 'node:assert/strict'
import { mount } from './adapter.js'

const data = Uint8Array.of(1, 2, 3, 4)
const log = []
const grant = {
  files: [{size:4},{size:1}], paths: ['DATA.PAC','Save/SAVE001.DAT'],
  saves: [['Save/SAVE001.DAT', Uint8Array.of(9)]],
  readAt(id, start, out) {
    assert.equal(id, 0)
    out.set(data.subarray(start, start + out.length))
    return out.length
  },
  write: (name, bytes) => log.push([name, bytes.slice()]),
  remove: name => log.push([name, null]),
}
const io = mount(grant)
assert.deepEqual(io.senaReadRange('./data.pac', 1, 2), Uint8Array.of(2, 3))
assert.throws(() => io.senaReadRange('data.pac', 1, 4))
assert.throws(() => io.senaReadRange('data.pac', -1, 1))
assert.throws(() => io.senaReadRange('data.pac', NaN, 1))
assert.throws(() => io.senaSave('save/../DATA.PAC', data))
assert.throws(() => io.senaSave('DATA.PAC', data))
assert.throws(() => mount({...grant, paths:['DATA.PAC','data.pac']}))
assert.equal(io.senaReadFile('save/save001.dat')[0], 9)
io.senaSave('./save/save001.dat', data)
data[0] = 8
assert.equal(io.senaReadFile('save/save001.dat')[0], 1)
assert.deepEqual(log[0], ['Save/SAVE001.DAT', Uint8Array.of(1,2,3,4)])
io.senaDelete('SAVE/save001.dat')
assert.equal(io.senaFileExists('save/save001.dat'), false)
assert.deepEqual(log[1], ['Save/SAVE001.DAT', null])
assert.equal(mount({...grant, saves:[]}).senaFileExists('save/save001.dat'), false)
