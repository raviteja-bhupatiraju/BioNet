"""Original SVG drawings for BioNet diagram widgets (lane L-tutorial-u47). Simple shapes, no images."""
HEAD = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 220" font-family="sans-serif" font-size="12">'
DIFFUSION = HEAD + '''
<rect id="left_bath" x="10" y="20" width="185" height="180" fill="#e8f1fb" stroke="#4a6fa5"/>
<rect id="right_bath" x="205" y="20" width="185" height="180" fill="#f3f8fd" stroke="#4a6fa5"/>
<line id="membrane" x1="200" y1="20" x2="200" y2="200" stroke="#333" stroke-width="4" stroke-dasharray="8 6"/>
<g id="na_left" fill="#d9822b"><circle cx="40" cy="50" r="7"/><circle cx="80" cy="90" r="7"/><circle cx="120" cy="60" r="7"/><circle cx="60" cy="150" r="7"/><circle cx="150" cy="130" r="7"/><circle cx="100" cy="175" r="7"/></g>
<g id="cl_left" fill="#3a8a4f"><rect x="50" y="110" width="12" height="12"/><rect x="130" y="95" width="12" height="12"/><rect x="90" y="40" width="12" height="12"/><rect x="160" y="170" width="12" height="12"/></g>
<g id="na_right" fill="#d9822b"><circle cx="250" cy="70" r="7"/><circle cx="320" cy="140" r="7"/></g>
<g id="cl_right" fill="#3a8a4f"><rect x="290" y="90" width="12" height="12"/><rect x="340" y="60" width="12" height="12"/></g>
<g id="charge_layer"><text x="208" y="60" fill="#c0392b">+</text><text x="208" y="110" fill="#c0392b">+</text><text x="208" y="160" fill="#c0392b">+</text><text x="186" y="60" fill="#2c3e50">-</text><text x="186" y="110" fill="#2c3e50">-</text><text x="186" y="160" fill="#2c3e50">-</text></g>
<text x="20" y="215">more salt</text><text x="300" y="215">less salt</text>
</svg>'''
GATE = HEAD + '''
<rect id="membrane_band" x="0" y="80" width="400" height="60" fill="#f1e3c8"/>
<rect id="pore" x="170" y="60" width="60" height="100" rx="10" fill="#cfd8dc" stroke="#455a64" stroke-width="2"/>
<g id="m_gates" fill="#d9822b"><rect x="176" y="66" width="14" height="14"/><rect x="193" y="66" width="14" height="14"/><rect x="210" y="66" width="14" height="14"/></g>
<rect id="h_gate" x="186" y="140" width="28" height="14" fill="#7b1fa2"/>
<text x="240" y="76">three m gates (activation)</text><text x="240" y="152">one h gate (inactivation)</text>
<text x="10" y="40">outside</text><text x="10" y="190">inside</text>
<text id="open_fraction" x="10" y="210">open fraction of many channels: m x m x m x h</text>
</svg>'''
CIRCUIT = HEAD + '''
<line x1="20" y1="30" x2="380" y2="30" stroke="#333" stroke-width="2"/><line x1="20" y1="190" x2="380" y2="190" stroke="#333" stroke-width="2"/>
<g id="c_m"><line x1="50" y1="30" x2="50" y2="100" stroke="#333"/><line x1="35" y1="100" x2="65" y2="100" stroke="#333" stroke-width="3"/><line x1="35" y1="112" x2="65" y2="112" stroke="#333" stroke-width="3"/><line x1="50" y1="112" x2="50" y2="190" stroke="#333"/><text x="70" y="110">C</text></g>
<g id="g_na"><line x1="130" y1="30" x2="130" y2="70" stroke="#333"/><rect x="120" y="70" width="20" height="40" fill="none" stroke="#d9822b" stroke-width="2"/><line x1="112" y1="115" x2="148" y2="65" stroke="#d9822b"/><line x1="130" y1="110" x2="130" y2="140" stroke="#333"/><line x1="118" y1="140" x2="142" y2="140" stroke="#333" stroke-width="3"/><line x1="124" y1="148" x2="136" y2="148" stroke="#333"/><line x1="130" y1="148" x2="130" y2="190" stroke="#333"/><text x="146" y="95">Na</text></g>
<g id="g_k"><line x1="210" y1="30" x2="210" y2="70" stroke="#333"/><rect x="200" y="70" width="20" height="40" fill="none" stroke="#1976d2" stroke-width="2"/><line x1="192" y1="115" x2="228" y2="65" stroke="#1976d2"/><line x1="210" y1="110" x2="210" y2="140" stroke="#333"/><line x1="198" y1="140" x2="222" y2="140" stroke="#333" stroke-width="3"/><line x1="204" y1="148" x2="216" y2="148" stroke="#333"/><line x1="210" y1="148" x2="210" y2="190" stroke="#333"/><text x="226" y="95">K</text></g>
<g id="g_l"><line x1="290" y1="30" x2="290" y2="70" stroke="#333"/><rect x="280" y="70" width="20" height="40" fill="none" stroke="#555" stroke-width="2"/><line x1="290" y1="110" x2="290" y2="140" stroke="#333"/><line x1="278" y1="140" x2="302" y2="140" stroke="#333" stroke-width="3"/><line x1="284" y1="148" x2="296" y2="148" stroke="#333"/><line x1="290" y1="148" x2="290" y2="190" stroke="#333"/><text x="306" y="95">leak</text></g>
<g id="i_e"><line x1="360" y1="30" x2="360" y2="90" stroke="#333"/><circle cx="360" cy="110" r="18" fill="none" stroke="#333"/><line x1="360" y1="122" x2="360" y2="98" stroke="#333"/><line x1="360" y1="128" x2="360" y2="190" stroke="#333"/><text x="330" y="150">I</text></g>
<text x="150" y="215">inside (top), outside (bottom)</text>
</svg>'''
FLOW = HEAD + '''
<g id="node_v"><circle cx="40" cy="110" r="18" fill="#fff" stroke="#333"/><text x="34" y="114">V</text></g>
<g id="node_rates"><rect x="85" y="90" width="60" height="40" fill="#fff" stroke="#999"/><text x="92" y="114">alpha, beta</text></g>
<g id="node_inf_tau"><rect x="165" y="90" width="60" height="40" fill="#fff" stroke="#999"/><text x="171" y="114">x_inf, tau</text></g>
<g id="node_gates"><circle cx="260" cy="110" r="22" fill="#fff" stroke="#333"/><text x="246" y="114">m h n</text></g>
<g id="node_g"><rect x="300" y="90" width="40" height="40" fill="#fff" stroke="#999"/><text x="305" y="114">G</text></g>
<g id="node_sigma"><rect x="300" y="160" width="60" height="40" fill="#fff" stroke="#999"/><text x="306" y="184">sigma1, 2</text></g>
<g id="node_vinf"><rect x="160" y="160" width="80" height="40" fill="#fff" stroke="#999"/><text x="166" y="184">V_inf, tau_v</text></g>
<g id="node_input"><rect x="10" y="20" width="60" height="30" fill="#fff" stroke="#333" stroke-width="3"/><text x="18" y="40">I_inj</text></g>
<g stroke="#555" fill="none"><line x1="58" y1="110" x2="85" y2="110"/><line x1="145" y1="110" x2="165" y2="110"/><line x1="225" y1="110" x2="238" y2="110"/><line x1="282" y1="110" x2="300" y2="110"/><line x1="320" y1="130" x2="330" y2="160"/><line x1="300" y1="180" x2="240" y2="180"/><line x1="160" y1="180" x2="50" y2="128"/><line x1="40" y1="50" x2="200" y2="160"/></g>
</svg>'''
