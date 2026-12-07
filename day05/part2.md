Current (wrong) solution in TI-basic

:834→dim(L₁)
:Fill(0,L₁)
:seq(10^(X),X,0,11)→L₂
:1→L₁(1)
:0→S
:1→F
:While F
:0→F
:For(A,1,834)
:If L₁(A) and L₁(A)≠222222222222:Then
:1→Q
:For(B,0,11)
:iPart(L₁(A)/Q)→X
:If 1=X-10iPart(X/10):Then
:L₁(A)+Q→L₁(A)
:1→F
:12A-12+B→V
:iPart(V/1000)→D
:iPart(V/100)→I
:I-10D→E
:iPart(V/10)→J
:J-10I→G
:V-10J→H
:{iPart(V/3),J,V+8(1000(D=1)+100(E=1)+10(G=1)+(H=1)),V+3(100(V≥1000 and not(E))+10(V≥100 and not(G))+not(H))}→L₃
:If V<1112:9V→L₃(1+dim(L₃))
:If V<2000:5V→L₃(1+dim(L₃))
:If V<1000:Then
:10V+5→L₃(1+dim(L₃))
:10V+9→L₃(1+dim(L₃))
:End
:If V<4096:Then
:iPart(V/512)→O
:iPart(V/64)→P
:iPart(V/8)→R
:1000O+100(P-8O)+10(R-8P)+V-8R→L₃(1+dim(L₃))
:End
:For(K,1,dim(L₃))
:L₃(K)→W
:1+iPart(W/12)→C
:L₂(W-12C+13)→U
:iPart(L₁(C)/U)→X
:If not(X-10iPart(X/10)):Then
:L₁(C)+U→L₁(C)
:S+W→S
:End
:End
:End
:10Q→Q
:End:End:End
:Disp S
:End
