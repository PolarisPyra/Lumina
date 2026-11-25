
Margrete.exe:     file format pei-x86-64


Disassembly of section .text:

000000014007b6c0 <.text+0x7a6c0>:
   14007b6c0:	48 8b c4             	mov    rax,rsp
   14007b6c3:	48 89 58 20          	mov    QWORD PTR [rax+0x20],rbx
   14007b6c7:	55                   	push   rbp
   14007b6c8:	56                   	push   rsi
   14007b6c9:	57                   	push   rdi
   14007b6ca:	41 54                	push   r12
   14007b6cc:	41 55                	push   r13
   14007b6ce:	41 56                	push   r14
   14007b6d0:	41 57                	push   r15
   14007b6d2:	48 8d 68 a1          	lea    rbp,[rax-0x5f]
   14007b6d6:	48 81 ec 00 01 00 00 	sub    rsp,0x100
   14007b6dd:	0f 29 70 b8          	movaps XMMWORD PTR [rax-0x48],xmm6
   14007b6e1:	0f 29 78 a8          	movaps XMMWORD PTR [rax-0x58],xmm7
   14007b6e5:	44 0f 29 40 98       	movaps XMMWORD PTR [rax-0x68],xmm8
   14007b6ea:	44 0f 29 48 88       	movaps XMMWORD PTR [rax-0x78],xmm9
   14007b6ef:	48 8b 05 ca 62 37 00 	mov    rax,QWORD PTR [rip+0x3762ca]        # 0x1403f19c0
   14007b6f6:	48 33 c4             	xor    rax,rsp
   14007b6f9:	48 89 45 df          	mov    QWORD PTR [rbp-0x21],rax
   14007b6fd:	49 8b c0             	mov    rax,r8
   14007b700:	48 89 44 24 58       	mov    QWORD PTR [rsp+0x58],rax
   14007b705:	88 54 24 28          	mov    BYTE PTR [rsp+0x28],dl
   14007b709:	48 8b d9             	mov    rbx,rcx
   14007b70c:	48 89 4c 24 20       	mov    QWORD PTR [rsp+0x20],rcx
   14007b711:	48 83 c1 08          	add    rcx,0x8
   14007b715:	48 89 4c 24 50       	mov    QWORD PTR [rsp+0x50],rcx
   14007b71a:	4d 85 c0             	test   r8,r8
   14007b71d:	75 0b                	jne    0x14007b72a
   14007b71f:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   14007b722:	48 05 28 03 00 00    	add    rax,0x328
   14007b728:	eb 05                	jmp    0x14007b72f
   14007b72a:	48 89 4c 24 50       	mov    QWORD PTR [rsp+0x50],rcx
   14007b72f:	4c 8b 30             	mov    r14,QWORD PTR [rax]
   14007b732:	4c 89 74 24 40       	mov    QWORD PTR [rsp+0x40],r14
   14007b737:	48 8b 40 08          	mov    rax,QWORD PTR [rax+0x8]
   14007b73b:	48 89 45 87          	mov    QWORD PTR [rbp-0x79],rax
   14007b73f:	4c 3b f0             	cmp    r14,rax
   14007b742:	0f 84 61 16 00 00    	je     0x14007cda9
   14007b748:	bf 30 00 00 00       	mov    edi,0x30
   14007b74d:	f2 44 0f 10 0d 22 cf 	movsd  xmm9,QWORD PTR [rip+0x31cf22]        # 0x140398678
   14007b754:	31 00 
   14007b756:	f2 44 0f 10 05 f1 cf 	movsd  xmm8,QWORD PTR [rip+0x31cff1]        # 0x140398750
   14007b75d:	31 00 
   14007b75f:	f3 0f 10 3d 19 d0 31 	movss  xmm7,DWORD PTR [rip+0x31d019]        # 0x140398780
   14007b766:	00 
   14007b767:	49 8b 46 08          	mov    rax,QWORD PTR [r14+0x8]
   14007b76b:	48 85 c0             	test   rax,rax
   14007b76e:	74 04                	je     0x14007b774
   14007b770:	f0 ff 40 08          	lock inc DWORD PTR [rax+0x8]
   14007b774:	4d 8b 2e             	mov    r13,QWORD PTR [r14]
   14007b777:	4c 89 6d 8f          	mov    QWORD PTR [rbp-0x71],r13
   14007b77b:	4c 89 6d bf          	mov    QWORD PTR [rbp-0x41],r13
   14007b77f:	49 8b 76 08          	mov    rsi,QWORD PTR [r14+0x8]
   14007b783:	48 89 74 24 38       	mov    QWORD PTR [rsp+0x38],rsi
   14007b788:	48 89 75 c7          	mov    QWORD PTR [rbp-0x39],rsi
   14007b78c:	45 8b 5d 4c          	mov    r11d,DWORD PTR [r13+0x4c]
   14007b790:	45 33 d2             	xor    r10d,r10d
   14007b793:	41 0f 28 c9          	movaps xmm1,xmm9
   14007b797:	45 33 ff             	xor    r15d,r15d
   14007b79a:	44 89 7c 24 2c       	mov    DWORD PTR [rsp+0x2c],r15d
   14007b79f:	45 33 e4             	xor    r12d,r12d
   14007b7a2:	44 89 64 24 30       	mov    DWORD PTR [rsp+0x30],r12d
   14007b7a7:	45 85 db             	test   r11d,r11d
   14007b7aa:	0f 84 ad 00 00 00    	je     0x14007b85d
   14007b7b0:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   14007b7b3:	48 8b 88 70 03 00 00 	mov    rcx,QWORD PTR [rax+0x370]
   14007b7ba:	48 8b 98 78 03 00 00 	mov    rbx,QWORD PTR [rax+0x378]
   14007b7c1:	48 3b cb             	cmp    rcx,rbx
   14007b7c4:	74 5b                	je     0x14007b821
   14007b7c6:	66 66 0f 1f 84 00 00 	data16 nop WORD PTR [rax+rax*1+0x0]
   14007b7cd:	00 00 00 
   14007b7d0:	48 8b 11             	mov    rdx,QWORD PTR [rcx]
   14007b7d3:	44 8b 42 20          	mov    r8d,DWORD PTR [rdx+0x20]
   14007b7d7:	41 8b c0             	mov    eax,r8d
   14007b7da:	41 2b c7             	sub    eax,r15d
   14007b7dd:	69 c0 80 07 00 00    	imul   eax,eax,0x780
   14007b7e3:	66 0f 6e c0          	movd   xmm0,eax
   14007b7e7:	f3 0f e6 c0          	cvtdq2pd xmm0,xmm0
   14007b7eb:	f2 0f 59 c1          	mulsd  xmm0,xmm1
   14007b7ef:	f2 44 0f 2c c8       	cvttsd2si r9d,xmm0
   14007b7f4:	45 03 ca             	add    r9d,r10d
   14007b7f7:	45 3b cb             	cmp    r9d,r11d
   14007b7fa:	7d 25                	jge    0x14007b821
   14007b7fc:	45 8b f8             	mov    r15d,r8d
   14007b7ff:	66 0f 6e 4a 24       	movd   xmm1,DWORD PTR [rdx+0x24]
   14007b804:	f3 0f e6 c9          	cvtdq2pd xmm1,xmm1
   14007b808:	66 0f 6e 42 28       	movd   xmm0,DWORD PTR [rdx+0x28]
   14007b80d:	f3 0f e6 c0          	cvtdq2pd xmm0,xmm0
   14007b811:	f2 0f 5e c8          	divsd  xmm1,xmm0
   14007b815:	45 8b d1             	mov    r10d,r9d
   14007b818:	48 83 c1 10          	add    rcx,0x10
   14007b81c:	48 3b cb             	cmp    rcx,rbx
   14007b81f:	75 af                	jne    0x14007b7d0
   14007b821:	45 2b da             	sub    r11d,r10d
   14007b824:	66 41 0f 6e c3       	movd   xmm0,r11d
   14007b829:	f3 0f e6 c0          	cvtdq2pd xmm0,xmm0
   14007b82d:	f2 41 0f 5e c0       	divsd  xmm0,xmm8
   14007b832:	f2 0f 5e c1          	divsd  xmm0,xmm1
   14007b836:	f2 0f 2c c8          	cvttsd2si ecx,xmm0
   14007b83a:	44 03 f9             	add    r15d,ecx
   14007b83d:	44 89 7c 24 2c       	mov    DWORD PTR [rsp+0x2c],r15d
   14007b842:	f2 41 0f 59 c8       	mulsd  xmm1,xmm8
   14007b847:	f2 0f 2c c9          	cvttsd2si ecx,xmm1
   14007b84b:	41 8b c3             	mov    eax,r11d
   14007b84e:	99                   	cdq
   14007b84f:	f7 f9                	idiv   ecx
   14007b851:	44 8b e2             	mov    r12d,edx
   14007b854:	89 54 24 30          	mov    DWORD PTR [rsp+0x30],edx
   14007b858:	48 8b 5c 24 20       	mov    rbx,QWORD PTR [rsp+0x20]
   14007b85d:	8b 43 20             	mov    eax,DWORD PTR [rbx+0x20]
   14007b860:	41 39 45 50          	cmp    DWORD PTR [r13+0x50],eax
   14007b864:	74 3e                	je     0x14007b8a4
   14007b866:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14007b86a:	48 83 c1 10          	add    rcx,0x10
   14007b86e:	48 8d 15 d3 f3 30 00 	lea    rdx,[rip+0x30f3d3]        # 0x14038ac48
   14007b875:	e8 86 ce fd ff       	call   0x140058700
   14007b87a:	48 8d 15 cf 5a 2d 00 	lea    rdx,[rip+0x2d5acf]        # 0x140351350
   14007b881:	48 8b c8             	mov    rcx,rax
   14007b884:	e8 77 ce fd ff       	call   0x140058700
   14007b889:	41 8b 55 50          	mov    edx,DWORD PTR [r13+0x50]
   14007b88d:	48 8b c8             	mov    rcx,rax
   14007b890:	e8 7b b6 fd ff       	call   0x140056f10
   14007b895:	48 8b c8             	mov    rcx,rax
   14007b898:	e8 23 d1 fd ff       	call   0x1400589c0
   14007b89d:	41 8b 45 50          	mov    eax,DWORD PTR [r13+0x50]
   14007b8a1:	89 43 20             	mov    DWORD PTR [rbx+0x20],eax
   14007b8a4:	41 8b 45 24          	mov    eax,DWORD PTR [r13+0x24]
   14007b8a8:	ff c8                	dec    eax
   14007b8aa:	83 f8 0a             	cmp    eax,0xa
   14007b8ad:	0f 87 5f 14 00 00    	ja     0x14007cd12
   14007b8b3:	48 98                	cdqe
   14007b8b5:	48 8d 15 44 47 f8 ff 	lea    rdx,[rip+0xfffffffffff84744]        # 0x140000000
   14007b8bc:	8b 8c 82 e4 cd 07 00 	mov    ecx,DWORD PTR [rdx+rax*4+0x7cde4]
   14007b8c3:	48 03 ca             	add    rcx,rdx
   14007b8c6:	ff e1                	jmp    rcx
   14007b8c8:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14007b8cc:	48 83 c1 10          	add    rcx,0x10
   14007b8d0:	48 8d 15 09 cc 2c 00 	lea    rdx,[rip+0x2ccc09]        # 0x1403484e0
   14007b8d7:	e8 24 ce fd ff       	call   0x140058700
   14007b8dc:	41 8b d7             	mov    edx,r15d
   14007b8df:	48 8b c8             	mov    rcx,rax
   14007b8e2:	e8 29 b6 fd ff       	call   0x140056f10
   14007b8e7:	48 8b c8             	mov    rcx,rax
   14007b8ea:	48 8d 15 db f2 30 00 	lea    rdx,[rip+0x30f2db]        # 0x14038abcc
   14007b8f1:	e8 0a ce fd ff       	call   0x140058700
   14007b8f6:	41 8b d4             	mov    edx,r12d
   14007b8f9:	48 8b c8             	mov    rcx,rax
   14007b8fc:	e8 0f b6 fd ff       	call   0x140056f10
   14007b901:	48 8d 15 80 ef 30 00 	lea    rdx,[rip+0x30ef80]        # 0x14038a888
   14007b908:	48 8b c8             	mov    rcx,rax
   14007b90b:	e8 f0 cd fd ff       	call   0x140058700
   14007b910:	48 8b c8             	mov    rcx,rax
   14007b913:	48 8d 15 9e 5a 2d 00 	lea    rdx,[rip+0x2d5a9e]        # 0x1403513b8
   14007b91a:	e8 e1 cd fd ff       	call   0x140058700
   14007b91f:	48 8b c8             	mov    rcx,rax
   14007b922:	e8 99 d0 fd ff       	call   0x1400589c0
   14007b927:	e9 e6 13 00 00       	jmp    0x14007cd12
   14007b92c:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14007b930:	48 83 c1 10          	add    rcx,0x10
   14007b934:	48 8d 15 a5 cb 2c 00 	lea    rdx,[rip+0x2ccba5]        # 0x1403484e0
   14007b93b:	e8 c0 cd fd ff       	call   0x140058700
   14007b940:	41 8b d7             	mov    edx,r15d
   14007b943:	48 8b c8             	mov    rcx,rax
   14007b946:	e8 c5 b5 fd ff       	call   0x140056f10
   14007b94b:	48 8b c8             	mov    rcx,rax
   14007b94e:	48 8d 15 77 f2 30 00 	lea    rdx,[rip+0x30f277]        # 0x14038abcc
   14007b955:	e8 a6 cd fd ff       	call   0x140058700
   14007b95a:	41 8b d4             	mov    edx,r12d
   14007b95d:	48 8b c8             	mov    rcx,rax
   14007b960:	e8 ab b5 fd ff       	call   0x140056f10
   14007b965:	48 8d 15 1c ef 30 00 	lea    rdx,[rip+0x30ef1c]        # 0x14038a888
   14007b96c:	48 8b c8             	mov    rcx,rax
   14007b96f:	e8 8c cd fd ff       	call   0x140058700
   14007b974:	48 8d 15 1d 5a 2d 00 	lea    rdx,[rip+0x2d5a1d]        # 0x140351398
   14007b97b:	48 8b c8             	mov    rcx,rax
   14007b97e:	e8 7d cd fd ff       	call   0x140058700
   14007b983:	4c 8b c0             	mov    r8,rax
   14007b986:	41 8b 55 38          	mov    edx,DWORD PTR [r13+0x38]
   14007b98a:	83 c2 10             	add    edx,0x10
   14007b98d:	75 05                	jne    0x14007b994
   14007b98f:	0f b7 d7             	movzx  edx,di
   14007b992:	eb 28                	jmp    0x14007b9bc
   14007b994:	83 fa 09             	cmp    edx,0x9
   14007b997:	77 06                	ja     0x14007b99f
   14007b999:	66 83 c2 30          	add    dx,0x30
   14007b99d:	eb 1d                	jmp    0x14007b9bc
   14007b99f:	83 fa 24             	cmp    edx,0x24
   14007b9a2:	73 06                	jae    0x14007b9aa
   14007b9a4:	66 83 c2 37          	add    dx,0x37
   14007b9a8:	eb 12                	jmp    0x14007b9bc
   14007b9aa:	8d 4a 3d             	lea    ecx,[rdx+0x3d]
   14007b9ad:	b8 7a 00 00 00       	mov    eax,0x7a
   14007b9b2:	83 fa 3e             	cmp    edx,0x3e
   14007b9b5:	66 0f 42 c1          	cmovb  ax,cx
   14007b9b9:	0f b7 d0             	movzx  edx,ax
   14007b9bc:	49 8b c8             	mov    rcx,r8
   14007b9bf:	e8 7c 14 00 00       	call   0x14007ce40
   14007b9c4:	4c 8b c0             	mov    r8,rax
   14007b9c7:	41 8b 55 3c          	mov    edx,DWORD PTR [r13+0x3c]
   14007b9cb:	85 d2                	test   edx,edx
   14007b9cd:	75 05                	jne    0x14007b9d4
   14007b9cf:	0f b7 d7             	movzx  edx,di
   14007b9d2:	eb 1d                	jmp    0x14007b9f1
   14007b9d4:	83 fa 09             	cmp    edx,0x9
   14007b9d7:	77 06                	ja     0x14007b9df
   14007b9d9:	66 83 c2 30          	add    dx,0x30
   14007b9dd:	eb 12                	jmp    0x14007b9f1
   14007b9df:	8d 4a 37             	lea    ecx,[rdx+0x37]
   14007b9e2:	b8 5a 00 00 00       	mov    eax,0x5a
   14007b9e7:	83 fa 24             	cmp    edx,0x24
   14007b9ea:	66 0f 42 c1          	cmovb  ax,cx
   14007b9ee:	0f b7 d0             	movzx  edx,ax
   14007b9f1:	49 8b c8             	mov    rcx,r8
   14007b9f4:	e8 47 14 00 00       	call   0x14007ce40
   14007b9f9:	48 8b c8             	mov    rcx,rax
   14007b9fc:	e8 bf cf fd ff       	call   0x1400589c0
   14007ba01:	e9 0c 13 00 00       	jmp    0x14007cd12
   14007ba06:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14007ba0a:	48 83 c1 10          	add    rcx,0x10
   14007ba0e:	48 8d 15 cb ca 2c 00 	lea    rdx,[rip+0x2ccacb]        # 0x1403484e0
   14007ba15:	e8 e6 cc fd ff       	call   0x140058700
   14007ba1a:	41 8b d7             	mov    edx,r15d
   14007ba1d:	48 8b c8             	mov    rcx,rax
   14007ba20:	e8 eb b4 fd ff       	call   0x140056f10
   14007ba25:	48 8b c8             	mov    rcx,rax
   14007ba28:	48 8d 15 9d f1 30 00 	lea    rdx,[rip+0x30f19d]        # 0x14038abcc
   14007ba2f:	e8 cc cc fd ff       	call   0x140058700
   14007ba34:	41 8b d4             	mov    edx,r12d
   14007ba37:	48 8b c8             	mov    rcx,rax
   14007ba3a:	e8 d1 b4 fd ff       	call   0x140056f10
   14007ba3f:	48 8d 15 42 ee 30 00 	lea    rdx,[rip+0x30ee42]        # 0x14038a888
   14007ba46:	48 8b c8             	mov    rcx,rax
   14007ba49:	e8 b2 cc fd ff       	call   0x140058700
   14007ba4e:	48 8b c8             	mov    rcx,rax
   14007ba51:	48 8d 15 00 f2 30 00 	lea    rdx,[rip+0x30f200]        # 0x14038ac58
   14007ba58:	e8 a3 cc fd ff       	call   0x140058700
   14007ba5d:	4c 8b c0             	mov    r8,rax
   14007ba60:	41 8b 55 38          	mov    edx,DWORD PTR [r13+0x38]
   14007ba64:	83 c2 10             	add    edx,0x10
   14007ba67:	75 05                	jne    0x14007ba6e
   14007ba69:	0f b7 d7             	movzx  edx,di
   14007ba6c:	eb 28                	jmp    0x14007ba96
   14007ba6e:	83 fa 09             	cmp    edx,0x9
   14007ba71:	77 06                	ja     0x14007ba79
   14007ba73:	66 83 c2 30          	add    dx,0x30
   14007ba77:	eb 1d                	jmp    0x14007ba96
   14007ba79:	83 fa 24             	cmp    edx,0x24
   14007ba7c:	73 06                	jae    0x14007ba84
   14007ba7e:	66 83 c2 37          	add    dx,0x37
   14007ba82:	eb 12                	jmp    0x14007ba96
   14007ba84:	8d 4a 3d             	lea    ecx,[rdx+0x3d]
   14007ba87:	b8 7a 00 00 00       	mov    eax,0x7a
   14007ba8c:	83 fa 3e             	cmp    edx,0x3e
   14007ba8f:	66 0f 42 c1          	cmovb  ax,cx
   14007ba93:	0f b7 d0             	movzx  edx,ax
   14007ba96:	49 8b c8             	mov    rcx,r8
   14007ba99:	e8 a2 13 00 00       	call   0x14007ce40
   14007ba9e:	4c 8b c0             	mov    r8,rax
   14007baa1:	41 8b 55 3c          	mov    edx,DWORD PTR [r13+0x3c]
   14007baa5:	85 d2                	test   edx,edx
   14007baa7:	75 05                	jne    0x14007baae
   14007baa9:	0f b7 d7             	movzx  edx,di
   14007baac:	eb 1d                	jmp    0x14007bacb
   14007baae:	83 fa 09             	cmp    edx,0x9
   14007bab1:	77 06                	ja     0x14007bab9
   14007bab3:	66 83 c2 30          	add    dx,0x30
   14007bab7:	eb 12                	jmp    0x14007bacb
   14007bab9:	8d 4a 37             	lea    ecx,[rdx+0x37]
   14007babc:	b8 5a 00 00 00       	mov    eax,0x5a
   14007bac1:	83 fa 24             	cmp    edx,0x24
   14007bac4:	66 0f 42 c1          	cmovb  ax,cx
   14007bac8:	0f b7 d0             	movzx  edx,ax
   14007bacb:	49 8b c8             	mov    rcx,r8
   14007bace:	e8 6d 13 00 00       	call   0x14007ce40
   14007bad3:	41 8b 4d 2c          	mov    ecx,DWORD PTR [r13+0x2c]
   14007bad7:	83 c1 fd             	add    ecx,0xfffffffd
   14007bada:	83 f9 0b             	cmp    ecx,0xb
   14007badd:	77 5f                	ja     0x14007bb3e
   14007badf:	48 63 c9             	movsxd rcx,ecx
   14007bae2:	4c 8d 05 17 45 f8 ff 	lea    r8,[rip+0xfffffffffff84517]        # 0x140000000
   14007bae9:	41 8b 94 88 10 ce 07 	mov    edx,DWORD PTR [r8+rcx*4+0x7ce10]
   14007baf0:	00 
   14007baf1:	49 03 d0             	add    rdx,r8
   14007baf4:	ff e2                	jmp    rdx
   14007baf6:	48 8d 15 07 d2 2c 00 	lea    rdx,[rip+0x2cd207]        # 0x140348d04
   14007bafd:	eb 46                	jmp    0x14007bb45
   14007baff:	48 8d 15 b6 d1 2c 00 	lea    rdx,[rip+0x2cd1b6]        # 0x140348cbc
   14007bb06:	eb 3d                	jmp    0x14007bb45
   14007bb08:	48 8d 15 e5 58 2d 00 	lea    rdx,[rip+0x2d58e5]        # 0x1403513f4
   14007bb0f:	eb 34                	jmp    0x14007bb45
   14007bb11:	48 8d 15 60 f1 30 00 	lea    rdx,[rip+0x30f160]        # 0x14038ac78
   14007bb18:	eb 2b                	jmp    0x14007bb45
   14007bb1a:	48 8d 15 af d1 2c 00 	lea    rdx,[rip+0x2cd1af]        # 0x140348cd0
   14007bb21:	eb 22                	jmp    0x14007bb45
   14007bb23:	48 8d 15 aa d1 2c 00 	lea    rdx,[rip+0x2cd1aa]        # 0x140348cd4
   14007bb2a:	eb 19                	jmp    0x14007bb45
   14007bb2c:	48 8d 15 39 f1 30 00 	lea    rdx,[rip+0x30f139]        # 0x14038ac6c
   14007bb33:	eb 10                	jmp    0x14007bb45
   14007bb35:	48 8d 15 40 f1 30 00 	lea    rdx,[rip+0x30f140]        # 0x14038ac7c
   14007bb3c:	eb 07                	jmp    0x14007bb45
   14007bb3e:	48 8d 15 a3 d1 2c 00 	lea    rdx,[rip+0x2cd1a3]        # 0x140348ce8
   14007bb45:	48 8b c8             	mov    rcx,rax
   14007bb48:	e8 b3 cb fd ff       	call   0x140058700
   14007bb4d:	48 8b c8             	mov    rcx,rax
   14007bb50:	e8 6b ce fd ff       	call   0x1400589c0
   14007bb55:	e9 b8 11 00 00       	jmp    0x14007cd12
   14007bb5a:	41 8b 4d 2c          	mov    ecx,DWORD PTR [r13+0x2c]
   14007bb5e:	83 e9 05             	sub    ecx,0x5
   14007bb61:	74 17                	je     0x14007bb7a
   14007bb63:	83 f9 01             	cmp    ecx,0x1
   14007bb66:	74 09                	je     0x14007bb71
   14007bb68:	48 8d 1d 85 58 2d 00 	lea    rbx,[rip+0x2d5885]        # 0x1403513f4
   14007bb6f:	eb 10                	jmp    0x14007bb81
   14007bb71:	48 8d 1d 5c d1 2c 00 	lea    rbx,[rip+0x2cd15c]        # 0x140348cd4
   14007bb78:	eb 07                	jmp    0x14007bb81
   14007bb7a:	48 8d 1d 4f d1 2c 00 	lea    rbx,[rip+0x2cd14f]        # 0x140348cd0
   14007bb81:	48 8b 4c 24 20       	mov    rcx,QWORD PTR [rsp+0x20]
   14007bb86:	48 8b 49 18          	mov    rcx,QWORD PTR [rcx+0x18]
   14007bb8a:	48 83 c1 10          	add    rcx,0x10
   14007bb8e:	48 8d 15 4b c9 2c 00 	lea    rdx,[rip+0x2cc94b]        # 0x1403484e0
   14007bb95:	e8 66 cb fd ff       	call   0x140058700
   14007bb9a:	41 8b d7             	mov    edx,r15d
   14007bb9d:	48 8b c8             	mov    rcx,rax
   14007bba0:	e8 6b b3 fd ff       	call   0x140056f10
   14007bba5:	48 8b c8             	mov    rcx,rax
   14007bba8:	48 8d 15 1d f0 30 00 	lea    rdx,[rip+0x30f01d]        # 0x14038abcc
   14007bbaf:	e8 4c cb fd ff       	call   0x140058700
   14007bbb4:	41 8b d4             	mov    edx,r12d
   14007bbb7:	48 8b c8             	mov    rcx,rax
   14007bbba:	e8 51 b3 fd ff       	call   0x140056f10
   14007bbbf:	48 8d 15 c2 ec 30 00 	lea    rdx,[rip+0x30ecc2]        # 0x14038a888
   14007bbc6:	48 8b c8             	mov    rcx,rax
   14007bbc9:	e8 32 cb fd ff       	call   0x140058700
   14007bbce:	48 8b c8             	mov    rcx,rax
   14007bbd1:	48 8d 15 c8 57 2d 00 	lea    rdx,[rip+0x2d57c8]        # 0x1403513a0
   14007bbd8:	e8 23 cb fd ff       	call   0x140058700
   14007bbdd:	4c 8b c0             	mov    r8,rax
   14007bbe0:	41 8b 55 38          	mov    edx,DWORD PTR [r13+0x38]
   14007bbe4:	83 c2 10             	add    edx,0x10
   14007bbe7:	75 05                	jne    0x14007bbee
   14007bbe9:	0f b7 d7             	movzx  edx,di
   14007bbec:	eb 28                	jmp    0x14007bc16
   14007bbee:	83 fa 09             	cmp    edx,0x9
   14007bbf1:	77 06                	ja     0x14007bbf9
   14007bbf3:	66 83 c2 30          	add    dx,0x30
   14007bbf7:	eb 1d                	jmp    0x14007bc16
   14007bbf9:	83 fa 24             	cmp    edx,0x24
   14007bbfc:	73 06                	jae    0x14007bc04
   14007bbfe:	66 83 c2 37          	add    dx,0x37
   14007bc02:	eb 12                	jmp    0x14007bc16
   14007bc04:	8d 4a 3d             	lea    ecx,[rdx+0x3d]
   14007bc07:	b8 7a 00 00 00       	mov    eax,0x7a
   14007bc0c:	83 fa 3e             	cmp    edx,0x3e
   14007bc0f:	66 0f 42 c1          	cmovb  ax,cx
   14007bc13:	0f b7 d0             	movzx  edx,ax
   14007bc16:	49 8b c8             	mov    rcx,r8
   14007bc19:	e8 22 12 00 00       	call   0x14007ce40
   14007bc1e:	4c 8b c0             	mov    r8,rax
   14007bc21:	41 8b 55 3c          	mov    edx,DWORD PTR [r13+0x3c]
   14007bc25:	85 d2                	test   edx,edx
   14007bc27:	75 05                	jne    0x14007bc2e
   14007bc29:	0f b7 d7             	movzx  edx,di
   14007bc2c:	eb 1d                	jmp    0x14007bc4b
   14007bc2e:	83 fa 09             	cmp    edx,0x9
   14007bc31:	77 06                	ja     0x14007bc39
   14007bc33:	66 83 c2 30          	add    dx,0x30
   14007bc37:	eb 12                	jmp    0x14007bc4b
   14007bc39:	8d 4a 37             	lea    ecx,[rdx+0x37]
   14007bc3c:	b8 5a 00 00 00       	mov    eax,0x5a
   14007bc41:	83 fa 24             	cmp    edx,0x24
   14007bc44:	66 0f 42 c1          	cmovb  ax,cx
   14007bc48:	0f b7 d0             	movzx  edx,ax
   14007bc4b:	49 8b c8             	mov    rcx,r8
   14007bc4e:	e8 ed 11 00 00       	call   0x14007ce40
   14007bc53:	48 8b d3             	mov    rdx,rbx
   14007bc56:	48 8b c8             	mov    rcx,rax
   14007bc59:	e8 a2 ca fd ff       	call   0x140058700
   14007bc5e:	48 8b c8             	mov    rcx,rax
   14007bc61:	e8 5a cd fd ff       	call   0x1400589c0
   14007bc66:	48 8b 5c 24 20       	mov    rbx,QWORD PTR [rsp+0x20]
   14007bc6b:	e9 a2 10 00 00       	jmp    0x14007cd12
   14007bc70:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14007bc74:	48 83 c1 10          	add    rcx,0x10
   14007bc78:	48 8d 15 61 c8 2c 00 	lea    rdx,[rip+0x2cc861]        # 0x1403484e0
   14007bc7f:	e8 7c ca fd ff       	call   0x140058700
   14007bc84:	41 8b d7             	mov    edx,r15d
   14007bc87:	48 8b c8             	mov    rcx,rax
   14007bc8a:	e8 81 b2 fd ff       	call   0x140056f10
   14007bc8f:	48 8b c8             	mov    rcx,rax
   14007bc92:	48 8d 15 33 ef 30 00 	lea    rdx,[rip+0x30ef33]        # 0x14038abcc
   14007bc99:	e8 62 ca fd ff       	call   0x140058700
   14007bc9e:	41 8b d4             	mov    edx,r12d
   14007bca1:	48 8b c8             	mov    rcx,rax
   14007bca4:	e8 67 b2 fd ff       	call   0x140056f10
   14007bca9:	48 8d 15 d8 eb 30 00 	lea    rdx,[rip+0x30ebd8]        # 0x14038a888
   14007bcb0:	48 8b c8             	mov    rcx,rax
   14007bcb3:	e8 48 ca fd ff       	call   0x140058700
   14007bcb8:	48 8d 15 e5 56 2d 00 	lea    rdx,[rip+0x2d56e5]        # 0x1403513a4
   14007bcbf:	e9 b7 fc ff ff       	jmp    0x14007b97b
   14007bcc4:	41 8b 45 28          	mov    eax,DWORD PTR [r13+0x28]
   14007bcc8:	83 f8 01             	cmp    eax,0x1
   14007bccb:	75 54                	jne    0x14007bd21
   14007bccd:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14007bcd1:	48 83 c1 10          	add    rcx,0x10
   14007bcd5:	48 8d 15 04 c8 2c 00 	lea    rdx,[rip+0x2cc804]        # 0x1403484e0
   14007bcdc:	e8 1f ca fd ff       	call   0x140058700
   14007bce1:	41 8b d7             	mov    edx,r15d
   14007bce4:	48 8b c8             	mov    rcx,rax
   14007bce7:	e8 24 b2 fd ff       	call   0x140056f10
   14007bcec:	48 8b c8             	mov    rcx,rax
   14007bcef:	48 8d 15 d6 ee 30 00 	lea    rdx,[rip+0x30eed6]        # 0x14038abcc
   14007bcf6:	e8 05 ca fd ff       	call   0x140058700
   14007bcfb:	41 8b d4             	mov    edx,r12d
   14007bcfe:	48 8b c8             	mov    rcx,rax
   14007bd01:	e8 0a b2 fd ff       	call   0x140056f10
   14007bd06:	48 8d 15 7b eb 30 00 	lea    rdx,[rip+0x30eb7b]        # 0x14038a888
   14007bd0d:	48 8b c8             	mov    rcx,rax
   14007bd10:	e8 eb c9 fd ff       	call   0x140058700
   14007bd15:	48 8d 15 8c 56 2d 00 	lea    rdx,[rip+0x2d568c]        # 0x1403513a8
   14007bd1c:	e9 5a fc ff ff       	jmp    0x14007b97b
   14007bd21:	83 f8 05             	cmp    eax,0x5
   14007bd24:	0f 85 e8 0f 00 00    	jne    0x14007cd12
   14007bd2a:	49 8b 55 78          	mov    rdx,QWORD PTR [r13+0x78]
   14007bd2e:	48 85 d2             	test   rdx,rdx
   14007bd31:	0f 84 db 0f 00 00    	je     0x14007cd12
   14007bd37:	83 7a 08 00          	cmp    DWORD PTR [rdx+0x8],0x0
   14007bd3b:	0f 84 d1 0f 00 00    	je     0x14007cd12
   14007bd41:	0f 57 c9             	xorps  xmm1,xmm1
   14007bd44:	f3 0f 7f 4d 8f       	movdqu XMMWORD PTR [rbp-0x71],xmm1
   14007bd49:	8b 42 08             	mov    eax,DWORD PTR [rdx+0x8]
   14007bd4c:	85 c0                	test   eax,eax
   14007bd4e:	74 12                	je     0x14007bd62
   14007bd50:	8d 48 01             	lea    ecx,[rax+0x1]
   14007bd53:	f0 0f b1 4a 08       	lock cmpxchg DWORD PTR [rdx+0x8],ecx
   14007bd58:	0f 84 a5 00 00 00    	je     0x14007be03
   14007bd5e:	85 c0                	test   eax,eax
   14007bd60:	75 ee                	jne    0x14007bd50
   14007bd62:	48 8b 5d 97          	mov    rbx,QWORD PTR [rbp-0x69]
   14007bd66:	48 8b 4c 24 20       	mov    rcx,QWORD PTR [rsp+0x20]
   14007bd6b:	48 8b 49 18          	mov    rcx,QWORD PTR [rcx+0x18]
   14007bd6f:	48 83 c1 10          	add    rcx,0x10
   14007bd73:	48 8d 15 66 c7 2c 00 	lea    rdx,[rip+0x2cc766]        # 0x1403484e0
   14007bd7a:	e8 81 c9 fd ff       	call   0x140058700
   14007bd7f:	48 8b 4d 8f          	mov    rcx,QWORD PTR [rbp-0x71]
   14007bd83:	41 8b 55 4c          	mov    edx,DWORD PTR [r13+0x4c]
   14007bd87:	2b 51 4c             	sub    edx,DWORD PTR [rcx+0x4c]
   14007bd8a:	48 8b c8             	mov    rcx,rax
   14007bd8d:	e8 7e b1 fd ff       	call   0x140056f10
   14007bd92:	48 8d 15 f3 ea 30 00 	lea    rdx,[rip+0x30eaf3]        # 0x14038a88c
   14007bd99:	48 8b c8             	mov    rcx,rax
   14007bd9c:	e8 5f c9 fd ff       	call   0x140058700
   14007bda1:	48 8b c8             	mov    rcx,rax
   14007bda4:	48 8d 15 01 56 2d 00 	lea    rdx,[rip+0x2d5601]        # 0x1403513ac
   14007bdab:	e8 50 c9 fd ff       	call   0x140058700
   14007bdb0:	48 8b c8             	mov    rcx,rax
   14007bdb3:	e8 08 cc fd ff       	call   0x1400589c0
   14007bdb8:	90                   	nop
   14007bdb9:	48 85 db             	test   rbx,rbx
   14007bdbc:	0f 84 a4 fe ff ff    	je     0x14007bc66
   14007bdc2:	b8 ff ff ff ff       	mov    eax,0xffffffff
   14007bdc7:	f0 0f c1 43 08       	lock xadd DWORD PTR [rbx+0x8],eax
   14007bdcc:	83 f8 01             	cmp    eax,0x1
   14007bdcf:	0f 85 91 fe ff ff    	jne    0x14007bc66
   14007bdd5:	48 8b 03             	mov    rax,QWORD PTR [rbx]
   14007bdd8:	48 8b cb             	mov    rcx,rbx
   14007bddb:	ff 10                	call   QWORD PTR [rax]
   14007bddd:	b8 ff ff ff ff       	mov    eax,0xffffffff
   14007bde2:	f0 0f c1 43 0c       	lock xadd DWORD PTR [rbx+0xc],eax
   14007bde7:	83 f8 01             	cmp    eax,0x1
   14007bdea:	0f 85 76 fe ff ff    	jne    0x14007bc66
   14007bdf0:	48 8b 03             	mov    rax,QWORD PTR [rbx]
   14007bdf3:	48 8b cb             	mov    rcx,rbx
   14007bdf6:	ff 50 08             	call   QWORD PTR [rax+0x8]
   14007bdf9:	48 8b 5c 24 20       	mov    rbx,QWORD PTR [rsp+0x20]
   14007bdfe:	e9 0f 0f 00 00       	jmp    0x14007cd12
   14007be03:	49 8b 45 70          	mov    rax,QWORD PTR [r13+0x70]
   14007be07:	48 89 45 8f          	mov    QWORD PTR [rbp-0x71],rax
   14007be0b:	49 8b 5d 78          	mov    rbx,QWORD PTR [r13+0x78]
   14007be0f:	48 89 5d 97          	mov    QWORD PTR [rbp-0x69],rbx
   14007be13:	e9 4e ff ff ff       	jmp    0x14007bd66
   14007be18:	41 83 7d 28 01       	cmp    DWORD PTR [r13+0x28],0x1
   14007be1d:	0f 85 ef 0e 00 00    	jne    0x14007cd12
   14007be23:	33 c0                	xor    eax,eax
   14007be25:	0f 57 c9             	xorps  xmm1,xmm1
   14007be28:	f3 0f 7f 4d 8f       	movdqu XMMWORD PTR [rbp-0x71],xmm1
   14007be2d:	48 89 45 9f          	mov    QWORD PTR [rbp-0x61],rax
   14007be31:	40 b6 01             	mov    sil,0x1
   14007be34:	49 8b 85 80 00 00 00 	mov    rax,QWORD PTR [r13+0x80]
   14007be3b:	4c 8b 70 18          	mov    r14,QWORD PTR [rax+0x18]
   14007be3f:	48 8b 78 10          	mov    rdi,QWORD PTR [rax+0x10]
   14007be43:	49 3b fe             	cmp    rdi,r14
   14007be46:	0f 84 71 02 00 00    	je     0x14007c0bd
   14007be4c:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
   14007be50:	8b 43 20             	mov    eax,DWORD PTR [rbx+0x20]
   14007be53:	39 47 20             	cmp    DWORD PTR [rdi+0x20],eax
   14007be56:	74 3c                	je     0x14007be94
   14007be58:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14007be5c:	48 83 c1 10          	add    rcx,0x10
   14007be60:	48 8d 15 e1 ed 30 00 	lea    rdx,[rip+0x30ede1]        # 0x14038ac48
   14007be67:	e8 94 c8 fd ff       	call   0x140058700
   14007be6c:	48 8d 15 dd 54 2d 00 	lea    rdx,[rip+0x2d54dd]        # 0x140351350
   14007be73:	48 8b c8             	mov    rcx,rax
   14007be76:	e8 85 c8 fd ff       	call   0x140058700
   14007be7b:	8b 57 20             	mov    edx,DWORD PTR [rdi+0x20]
   14007be7e:	48 8b c8             	mov    rcx,rax
   14007be81:	e8 8a b0 fd ff       	call   0x140056f10
   14007be86:	48 8b c8             	mov    rcx,rax
   14007be89:	e8 32 cb fd ff       	call   0x1400589c0
   14007be8e:	8b 47 20             	mov    eax,DWORD PTR [rdi+0x20]
   14007be91:	89 43 20             	mov    DWORD PTR [rbx+0x20],eax
   14007be94:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14007be98:	48 83 c1 10          	add    rcx,0x10
   14007be9c:	48 8d 15 3d c6 2c 00 	lea    rdx,[rip+0x2cc63d]        # 0x1403484e0
   14007bea3:	e8 58 c8 fd ff       	call   0x140058700
   14007bea8:	48 8b c8             	mov    rcx,rax
   14007beab:	40 84 f6             	test   sil,sil
   14007beae:	0f 84 08 01 00 00    	je     0x14007bfbc
   14007beb4:	41 8b d7             	mov    edx,r15d
   14007beb7:	e8 54 b0 fd ff       	call   0x140056f10
   14007bebc:	48 8b c8             	mov    rcx,rax
   14007bebf:	48 8d 15 06 ed 30 00 	lea    rdx,[rip+0x30ed06]        # 0x14038abcc
   14007bec6:	e8 35 c8 fd ff       	call   0x140058700
   14007becb:	41 8b d4             	mov    edx,r12d
   14007bece:	48 8b c8             	mov    rcx,rax
   14007bed1:	e8 3a b0 fd ff       	call   0x140056f10
   14007bed6:	48 8d 15 ab e9 30 00 	lea    rdx,[rip+0x30e9ab]        # 0x14038a888
   14007bedd:	48 8b c8             	mov    rcx,rax
   14007bee0:	e8 1b c8 fd ff       	call   0x140058700
   14007bee5:	48 8b c8             	mov    rcx,rax
   14007bee8:	48 8d 15 bd 54 2d 00 	lea    rdx,[rip+0x2d54bd]        # 0x1403513ac
   14007beef:	e8 0c c8 fd ff       	call   0x140058700
   14007bef4:	4c 8b c0             	mov    r8,rax
   14007bef7:	41 8b 55 38          	mov    edx,DWORD PTR [r13+0x38]
   14007befb:	83 c2 10             	add    edx,0x10
   14007befe:	75 0a                	jne    0x14007bf0a
   14007bf00:	be 30 00 00 00       	mov    esi,0x30
   14007bf05:	0f b7 d6             	movzx  edx,si
   14007bf08:	eb 2d                	jmp    0x14007bf37
   14007bf0a:	83 fa 09             	cmp    edx,0x9
   14007bf0d:	77 06                	ja     0x14007bf15
   14007bf0f:	66 83 c2 30          	add    dx,0x30
   14007bf13:	eb 1d                	jmp    0x14007bf32
   14007bf15:	83 fa 24             	cmp    edx,0x24
   14007bf18:	73 06                	jae    0x14007bf20
   14007bf1a:	66 83 c2 37          	add    dx,0x37
   14007bf1e:	eb 12                	jmp    0x14007bf32
   14007bf20:	8d 4a 3d             	lea    ecx,[rdx+0x3d]
   14007bf23:	b8 7a 00 00 00       	mov    eax,0x7a
   14007bf28:	83 fa 3e             	cmp    edx,0x3e
   14007bf2b:	66 0f 42 c1          	cmovb  ax,cx
   14007bf2f:	0f b7 d0             	movzx  edx,ax
   14007bf32:	be 30 00 00 00       	mov    esi,0x30
   14007bf37:	49 8b c8             	mov    rcx,r8
   14007bf3a:	e8 01 0f 00 00       	call   0x14007ce40
   14007bf3f:	4c 8b c0             	mov    r8,rax
   14007bf42:	41 8b 55 3c          	mov    edx,DWORD PTR [r13+0x3c]
   14007bf46:	85 d2                	test   edx,edx
   14007bf48:	75 05                	jne    0x14007bf4f
   14007bf4a:	0f b7 d6             	movzx  edx,si
   14007bf4d:	eb 1d                	jmp    0x14007bf6c
   14007bf4f:	83 fa 09             	cmp    edx,0x9
   14007bf52:	77 06                	ja     0x14007bf5a
   14007bf54:	66 83 c2 30          	add    dx,0x30
   14007bf58:	eb 12                	jmp    0x14007bf6c
   14007bf5a:	8d 4a 37             	lea    ecx,[rdx+0x37]
   14007bf5d:	b8 5a 00 00 00       	mov    eax,0x5a
   14007bf62:	83 fa 24             	cmp    edx,0x24
   14007bf65:	66 0f 42 c1          	cmovb  ax,cx
   14007bf69:	0f b7 d0             	movzx  edx,ax
   14007bf6c:	49 8b c8             	mov    rcx,r8
   14007bf6f:	e8 cc 0e 00 00       	call   0x14007ce40
   14007bf74:	48 8b d8             	mov    rbx,rax
   14007bf77:	41 8b 4d 34          	mov    ecx,DWORD PTR [r13+0x34]
   14007bf7b:	e8 80 f0 fc ff       	call   0x14004b000
   14007bf80:	8b d0                	mov    edx,eax
   14007bf82:	85 c0                	test   eax,eax
   14007bf84:	75 0b                	jne    0x14007bf91
   14007bf86:	0f b7 d6             	movzx  edx,si
   14007bf89:	40 32 f6             	xor    sil,sil
   14007bf8c:	e9 0a 01 00 00       	jmp    0x14007c09b
   14007bf91:	83 fa 09             	cmp    edx,0x9
   14007bf94:	77 0c                	ja     0x14007bfa2
   14007bf96:	66 83 c2 30          	add    dx,0x30
   14007bf9a:	40 32 f6             	xor    sil,sil
   14007bf9d:	e9 f9 00 00 00       	jmp    0x14007c09b
   14007bfa2:	8d 48 37             	lea    ecx,[rax+0x37]
   14007bfa5:	b8 5a 00 00 00       	mov    eax,0x5a
   14007bfaa:	83 fa 24             	cmp    edx,0x24
   14007bfad:	66 0f 42 c1          	cmovb  ax,cx
   14007bfb1:	0f b7 d0             	movzx  edx,ax
   14007bfb4:	40 32 f6             	xor    sil,sil
   14007bfb7:	e9 df 00 00 00       	jmp    0x14007c09b
   14007bfbc:	8b 17                	mov    edx,DWORD PTR [rdi]
   14007bfbe:	41 2b 55 4c          	sub    edx,DWORD PTR [r13+0x4c]
   14007bfc2:	e8 49 af fd ff       	call   0x140056f10
   14007bfc7:	48 8d 15 be e8 30 00 	lea    rdx,[rip+0x30e8be]        # 0x14038a88c
   14007bfce:	48 8b c8             	mov    rcx,rax
   14007bfd1:	e8 2a c7 fd ff       	call   0x140058700
   14007bfd6:	48 8d 15 db 53 2d 00 	lea    rdx,[rip+0x2d53db]        # 0x1403513b8
   14007bfdd:	80 7f 1c 00          	cmp    BYTE PTR [rdi+0x1c],0x0
   14007bfe1:	48 8d 0d c4 53 2d 00 	lea    rcx,[rip+0x2d53c4]        # 0x1403513ac
   14007bfe8:	48 0f 45 d1          	cmovne rdx,rcx
   14007bfec:	48 8b c8             	mov    rcx,rax
   14007bfef:	e8 0c c7 fd ff       	call   0x140058700
   14007bff4:	48 8b d8             	mov    rbx,rax
   14007bff7:	f3 0f 10 47 04       	movss  xmm0,DWORD PTR [rdi+0x4]
   14007bffc:	f3 0f 59 c7          	mulss  xmm0,xmm7
   14007c000:	e8 7f 18 23 00       	call   0x1402ad884
   14007c005:	f3 0f 2c d0          	cvttss2si edx,xmm0
   14007c009:	83 c2 10             	add    edx,0x10
   14007c00c:	75 07                	jne    0x14007c015
   14007c00e:	ba 30 00 00 00       	mov    edx,0x30
   14007c013:	eb 28                	jmp    0x14007c03d
   14007c015:	83 fa 09             	cmp    edx,0x9
   14007c018:	77 06                	ja     0x14007c020
   14007c01a:	66 83 c2 30          	add    dx,0x30
   14007c01e:	eb 1d                	jmp    0x14007c03d
   14007c020:	83 fa 24             	cmp    edx,0x24
   14007c023:	73 06                	jae    0x14007c02b
   14007c025:	66 83 c2 37          	add    dx,0x37
   14007c029:	eb 12                	jmp    0x14007c03d
   14007c02b:	8d 4a 3d             	lea    ecx,[rdx+0x3d]
   14007c02e:	b8 7a 00 00 00       	mov    eax,0x7a
   14007c033:	83 fa 3e             	cmp    edx,0x3e
   14007c036:	66 0f 42 c1          	cmovb  ax,cx
   14007c03a:	0f b7 d0             	movzx  edx,ax
   14007c03d:	48 8b cb             	mov    rcx,rbx
   14007c040:	e8 fb 0d 00 00       	call   0x14007ce40
   14007c045:	48 8b d8             	mov    rbx,rax
   14007c048:	f3 0f 10 47 08       	movss  xmm0,DWORD PTR [rdi+0x8]
   14007c04d:	f3 0f 59 c7          	mulss  xmm0,xmm7
   14007c051:	e8 2e 18 23 00       	call   0x1402ad884
   14007c056:	0f 28 f0             	movaps xmm6,xmm0
   14007c059:	f3 0f 10 47 04       	movss  xmm0,DWORD PTR [rdi+0x4]
   14007c05e:	f3 0f 59 c7          	mulss  xmm0,xmm7
   14007c062:	e8 1d 18 23 00       	call   0x1402ad884
   14007c067:	f3 0f 5c f0          	subss  xmm6,xmm0
   14007c06b:	f3 48 0f 2c ce       	cvttss2si rcx,xmm6
   14007c070:	85 c9                	test   ecx,ecx
   14007c072:	75 07                	jne    0x14007c07b
   14007c074:	b9 30 00 00 00       	mov    ecx,0x30
   14007c079:	eb 1d                	jmp    0x14007c098
   14007c07b:	83 f9 09             	cmp    ecx,0x9
   14007c07e:	77 06                	ja     0x14007c086
   14007c080:	66 83 c1 30          	add    cx,0x30
   14007c084:	eb 12                	jmp    0x14007c098
   14007c086:	8d 51 37             	lea    edx,[rcx+0x37]
   14007c089:	b8 5a 00 00 00       	mov    eax,0x5a
   14007c08e:	83 f9 24             	cmp    ecx,0x24
   14007c091:	66 0f 42 c2          	cmovb  ax,dx
   14007c095:	0f b7 c8             	movzx  ecx,ax
   14007c098:	0f b7 d1             	movzx  edx,cx
   14007c09b:	48 8b cb             	mov    rcx,rbx
   14007c09e:	e8 9d 0d 00 00       	call   0x14007ce40
   14007c0a3:	48 8b c8             	mov    rcx,rax
   14007c0a6:	e8 15 c9 fd ff       	call   0x1400589c0
   14007c0ab:	48 83 c7 24          	add    rdi,0x24
   14007c0af:	49 3b fe             	cmp    rdi,r14
   14007c0b2:	48 8b 5c 24 20       	mov    rbx,QWORD PTR [rsp+0x20]
   14007c0b7:	0f 85 93 fd ff ff    	jne    0x14007be50
   14007c0bd:	48 8d 4d 8f          	lea    rcx,[rbp-0x71]
   14007c0c1:	e8 9a 0d fd ff       	call   0x14004ce60
   14007c0c6:	e9 3d 0c 00 00       	jmp    0x14007cd08
   14007c0cb:	4d 8b 45 60          	mov    r8,QWORD PTR [r13+0x60]
   14007c0cf:	49 8b 4d 58          	mov    rcx,QWORD PTR [r13+0x58]
   14007c0d3:	48 8b c1             	mov    rax,rcx
   14007c0d6:	49 3b c8             	cmp    rcx,r8
   14007c0d9:	74 1d                	je     0x14007c0f8
   14007c0db:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
   14007c0e0:	48 8b 10             	mov    rdx,QWORD PTR [rax]
   14007c0e3:	83 7a 24 08          	cmp    DWORD PTR [rdx+0x24],0x8
   14007c0e7:	75 06                	jne    0x14007c0ef
   14007c0e9:	83 7a 28 01          	cmp    DWORD PTR [rdx+0x28],0x1
   14007c0ed:	74 09                	je     0x14007c0f8
   14007c0ef:	48 83 c0 10          	add    rax,0x10
   14007c0f3:	49 3b c0             	cmp    rax,r8
   14007c0f6:	75 e8                	jne    0x14007c0e0
   14007c0f8:	49 3b c0             	cmp    rax,r8
   14007c0fb:	0f 85 11 0c 00 00    	jne    0x14007cd12
   14007c101:	49 3b c8             	cmp    rcx,r8
   14007c104:	74 21                	je     0x14007c127
   14007c106:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   14007c109:	83 78 24 09          	cmp    DWORD PTR [rax+0x24],0x9
   14007c10d:	75 06                	jne    0x14007c115
   14007c10f:	83 78 28 01          	cmp    DWORD PTR [rax+0x28],0x1
   14007c113:	74 09                	je     0x14007c11e
   14007c115:	48 83 c1 10          	add    rcx,0x10
   14007c119:	49 3b c8             	cmp    rcx,r8
   14007c11c:	75 e8                	jne    0x14007c106
   14007c11e:	49 3b c8             	cmp    rcx,r8
   14007c121:	0f 85 eb 0b 00 00    	jne    0x14007cd12
   14007c127:	41 8b 4d 2c          	mov    ecx,DWORD PTR [r13+0x2c]
   14007c12b:	83 e9 03             	sub    ecx,0x3
   14007c12e:	74 41                	je     0x14007c171
   14007c130:	83 e9 04             	sub    ecx,0x4
   14007c133:	74 33                	je     0x14007c168
   14007c135:	83 e9 01             	sub    ecx,0x1
   14007c138:	74 25                	je     0x14007c15f
   14007c13a:	83 e9 01             	sub    ecx,0x1
   14007c13d:	74 17                	je     0x14007c156
   14007c13f:	83 f9 01             	cmp    ecx,0x1
   14007c142:	74 09                	je     0x14007c14d
   14007c144:	48 8d 1d 19 eb 30 00 	lea    rbx,[rip+0x30eb19]        # 0x14038ac64
   14007c14b:	eb 2b                	jmp    0x14007c178
   14007c14d:	48 8d 1d bc 52 2d 00 	lea    rbx,[rip+0x2d52bc]        # 0x140351410
   14007c154:	eb 22                	jmp    0x14007c178
   14007c156:	48 8d 1d ab 52 2d 00 	lea    rbx,[rip+0x2d52ab]        # 0x140351408
   14007c15d:	eb 19                	jmp    0x14007c178
   14007c15f:	48 8d 1d 9a 52 2d 00 	lea    rbx,[rip+0x2d529a]        # 0x140351400
   14007c166:	eb 10                	jmp    0x14007c178
   14007c168:	48 8d 1d 89 52 2d 00 	lea    rbx,[rip+0x2d5289]        # 0x1403513f8
   14007c16f:	eb 07                	jmp    0x14007c178
   14007c171:	48 8d 1d e4 ea 30 00 	lea    rbx,[rip+0x30eae4]        # 0x14038ac5c
   14007c178:	48 8b 4c 24 20       	mov    rcx,QWORD PTR [rsp+0x20]
   14007c17d:	48 8b 49 18          	mov    rcx,QWORD PTR [rcx+0x18]
   14007c181:	48 83 c1 10          	add    rcx,0x10
   14007c185:	48 8d 15 54 c3 2c 00 	lea    rdx,[rip+0x2cc354]        # 0x1403484e0
   14007c18c:	e8 6f c5 fd ff       	call   0x140058700
   14007c191:	41 8b d7             	mov    edx,r15d
   14007c194:	48 8b c8             	mov    rcx,rax
   14007c197:	e8 74 ad fd ff       	call   0x140056f10
   14007c19c:	48 8b c8             	mov    rcx,rax
   14007c19f:	48 8d 15 26 ea 30 00 	lea    rdx,[rip+0x30ea26]        # 0x14038abcc
   14007c1a6:	e8 55 c5 fd ff       	call   0x140058700
   14007c1ab:	41 8b d4             	mov    edx,r12d
   14007c1ae:	48 8b c8             	mov    rcx,rax
   14007c1b1:	e8 5a ad fd ff       	call   0x140056f10
   14007c1b6:	48 8d 15 cb e6 30 00 	lea    rdx,[rip+0x30e6cb]        # 0x14038a888
   14007c1bd:	48 8b c8             	mov    rcx,rax
   14007c1c0:	e8 3b c5 fd ff       	call   0x140058700
   14007c1c5:	48 8b c8             	mov    rcx,rax
   14007c1c8:	48 8d 15 e1 51 2d 00 	lea    rdx,[rip+0x2d51e1]        # 0x1403513b0
   14007c1cf:	e8 2c c5 fd ff       	call   0x140058700
   14007c1d4:	4c 8b c0             	mov    r8,rax
   14007c1d7:	41 8b 55 38          	mov    edx,DWORD PTR [r13+0x38]
   14007c1db:	83 c2 10             	add    edx,0x10
   14007c1de:	75 05                	jne    0x14007c1e5
   14007c1e0:	0f b7 d7             	movzx  edx,di
   14007c1e3:	eb 28                	jmp    0x14007c20d
   14007c1e5:	83 fa 09             	cmp    edx,0x9
   14007c1e8:	77 06                	ja     0x14007c1f0
   14007c1ea:	66 83 c2 30          	add    dx,0x30
   14007c1ee:	eb 1d                	jmp    0x14007c20d
   14007c1f0:	83 fa 24             	cmp    edx,0x24
   14007c1f3:	73 06                	jae    0x14007c1fb
   14007c1f5:	66 83 c2 37          	add    dx,0x37
   14007c1f9:	eb 12                	jmp    0x14007c20d
   14007c1fb:	8d 4a 3d             	lea    ecx,[rdx+0x3d]
   14007c1fe:	b8 7a 00 00 00       	mov    eax,0x7a
   14007c203:	83 fa 3e             	cmp    edx,0x3e
   14007c206:	66 0f 42 c1          	cmovb  ax,cx
   14007c20a:	0f b7 d0             	movzx  edx,ax
   14007c20d:	49 8b c8             	mov    rcx,r8
   14007c210:	e8 2b 0c 00 00       	call   0x14007ce40
   14007c215:	4c 8b c0             	mov    r8,rax
   14007c218:	41 8b 55 3c          	mov    edx,DWORD PTR [r13+0x3c]
   14007c21c:	85 d2                	test   edx,edx
   14007c21e:	75 05                	jne    0x14007c225
   14007c220:	0f b7 d7             	movzx  edx,di
   14007c223:	eb 1d                	jmp    0x14007c242
   14007c225:	83 fa 09             	cmp    edx,0x9
   14007c228:	77 06                	ja     0x14007c230
   14007c22a:	66 83 c2 30          	add    dx,0x30
   14007c22e:	eb 12                	jmp    0x14007c242
   14007c230:	8d 4a 37             	lea    ecx,[rdx+0x37]
   14007c233:	b8 5a 00 00 00       	mov    eax,0x5a
   14007c238:	83 fa 24             	cmp    edx,0x24
   14007c23b:	66 0f 42 c1          	cmovb  ax,cx
   14007c23f:	0f b7 d0             	movzx  edx,ax
   14007c242:	49 8b c8             	mov    rcx,r8
   14007c245:	e8 f6 0b 00 00       	call   0x14007ce40
   14007c24a:	48 8b c8             	mov    rcx,rax
   14007c24d:	48 8b d3             	mov    rdx,rbx
   14007c250:	e8 ab c4 fd ff       	call   0x140058700
   14007c255:	48 8d 15 94 51 2d 00 	lea    rdx,[rip+0x2d5194]        # 0x1403513f0
   14007c25c:	41 83 7d 30 01       	cmp    DWORD PTR [r13+0x30],0x1
   14007c261:	48 8d 0d 04 ea 30 00 	lea    rcx,[rip+0x30ea04]        # 0x14038ac6c
   14007c268:	48 0f 44 d1          	cmove  rdx,rcx
   14007c26c:	e9 e5 f9 ff ff       	jmp    0x14007bc56
   14007c271:	49 8b 55 78          	mov    rdx,QWORD PTR [r13+0x78]
   14007c275:	48 85 d2             	test   rdx,rdx
   14007c278:	0f 84 94 0a 00 00    	je     0x14007cd12
   14007c27e:	83 7a 08 00          	cmp    DWORD PTR [rdx+0x8],0x0
   14007c282:	0f 84 8a 0a 00 00    	je     0x14007cd12
   14007c288:	0f 57 c9             	xorps  xmm1,xmm1
   14007c28b:	f3 0f 7f 4d 8f       	movdqu XMMWORD PTR [rbp-0x71],xmm1
   14007c290:	41 83 7d 28 01       	cmp    DWORD PTR [r13+0x28],0x1
   14007c295:	8b 42 08             	mov    eax,DWORD PTR [rdx+0x8]
   14007c298:	0f 85 2a 01 00 00    	jne    0x14007c3c8
   14007c29e:	85 c0                	test   eax,eax
   14007c2a0:	74 0e                	je     0x14007c2b0
   14007c2a2:	8d 48 01             	lea    ecx,[rax+0x1]
   14007c2a5:	f0 0f b1 4a 08       	lock cmpxchg DWORD PTR [rdx+0x8],ecx
   14007c2aa:	74 75                	je     0x14007c321
   14007c2ac:	85 c0                	test   eax,eax
   14007c2ae:	75 f2                	jne    0x14007c2a2
   14007c2b0:	48 8b 5d 97          	mov    rbx,QWORD PTR [rbp-0x69]
   14007c2b4:	48 8b 4c 24 20       	mov    rcx,QWORD PTR [rsp+0x20]
   14007c2b9:	48 8b 49 18          	mov    rcx,QWORD PTR [rcx+0x18]
   14007c2bd:	48 83 c1 10          	add    rcx,0x10
   14007c2c1:	48 8d 15 18 c2 2c 00 	lea    rdx,[rip+0x2cc218]        # 0x1403484e0
   14007c2c8:	e8 33 c4 fd ff       	call   0x140058700
   14007c2cd:	41 8b d7             	mov    edx,r15d
   14007c2d0:	48 8b c8             	mov    rcx,rax
   14007c2d3:	e8 38 ac fd ff       	call   0x140056f10
   14007c2d8:	48 8b c8             	mov    rcx,rax
   14007c2db:	48 8d 15 ea e8 30 00 	lea    rdx,[rip+0x30e8ea]        # 0x14038abcc
   14007c2e2:	e8 19 c4 fd ff       	call   0x140058700
   14007c2e7:	41 8b d4             	mov    edx,r12d
   14007c2ea:	48 8b c8             	mov    rcx,rax
   14007c2ed:	e8 1e ac fd ff       	call   0x140056f10
   14007c2f2:	48 8d 15 8f e5 30 00 	lea    rdx,[rip+0x30e58f]        # 0x14038a888
   14007c2f9:	48 8b c8             	mov    rcx,rax
   14007c2fc:	e8 ff c3 fd ff       	call   0x140058700
   14007c301:	48 8b c8             	mov    rcx,rax
   14007c304:	48 8d 15 a9 50 2d 00 	lea    rdx,[rip+0x2d50a9]        # 0x1403513b4
   14007c30b:	e8 f0 c3 fd ff       	call   0x140058700
   14007c310:	4c 8b c0             	mov    r8,rax
   14007c313:	41 8b 55 38          	mov    edx,DWORD PTR [r13+0x38]
   14007c317:	83 c2 10             	add    edx,0x10
   14007c31a:	75 17                	jne    0x14007c333
   14007c31c:	0f b7 d7             	movzx  edx,di
   14007c31f:	eb 3a                	jmp    0x14007c35b
   14007c321:	49 8b 45 70          	mov    rax,QWORD PTR [r13+0x70]
   14007c325:	48 89 45 8f          	mov    QWORD PTR [rbp-0x71],rax
   14007c329:	49 8b 5d 78          	mov    rbx,QWORD PTR [r13+0x78]
   14007c32d:	48 89 5d 97          	mov    QWORD PTR [rbp-0x69],rbx
   14007c331:	eb 81                	jmp    0x14007c2b4
   14007c333:	83 fa 09             	cmp    edx,0x9
   14007c336:	77 06                	ja     0x14007c33e
   14007c338:	66 83 c2 30          	add    dx,0x30
   14007c33c:	eb 1d                	jmp    0x14007c35b
   14007c33e:	83 fa 24             	cmp    edx,0x24
   14007c341:	73 06                	jae    0x14007c349
   14007c343:	66 83 c2 37          	add    dx,0x37
   14007c347:	eb 12                	jmp    0x14007c35b
   14007c349:	8d 4a 3d             	lea    ecx,[rdx+0x3d]
   14007c34c:	b8 7a 00 00 00       	mov    eax,0x7a
   14007c351:	83 fa 3e             	cmp    edx,0x3e
   14007c354:	66 0f 42 c1          	cmovb  ax,cx
   14007c358:	0f b7 d0             	movzx  edx,ax
   14007c35b:	49 8b c8             	mov    rcx,r8
   14007c35e:	e8 dd 0a 00 00       	call   0x14007ce40
   14007c363:	4c 8b c0             	mov    r8,rax
   14007c366:	41 8b 55 3c          	mov    edx,DWORD PTR [r13+0x3c]
   14007c36a:	85 d2                	test   edx,edx
   14007c36c:	75 05                	jne    0x14007c373
   14007c36e:	0f b7 d7             	movzx  edx,di
   14007c371:	eb 1d                	jmp    0x14007c390
   14007c373:	83 fa 09             	cmp    edx,0x9
   14007c376:	77 06                	ja     0x14007c37e
   14007c378:	66 83 c2 30          	add    dx,0x30
   14007c37c:	eb 12                	jmp    0x14007c390
   14007c37e:	8d 4a 37             	lea    ecx,[rdx+0x37]
   14007c381:	b8 5a 00 00 00       	mov    eax,0x5a
   14007c386:	83 fa 24             	cmp    edx,0x24
   14007c389:	66 0f 42 c1          	cmovb  ax,cx
   14007c38d:	0f b7 d0             	movzx  edx,ax
   14007c390:	49 8b c8             	mov    rcx,r8
   14007c393:	e8 a8 0a 00 00       	call   0x14007ce40
   14007c398:	48 8b 4d 8f          	mov    rcx,QWORD PTR [rbp-0x71]
   14007c39c:	48 8d 15 4d 50 2d 00 	lea    rdx,[rip+0x2d504d]        # 0x1403513f0
   14007c3a3:	83 79 30 01          	cmp    DWORD PTR [rcx+0x30],0x1
   14007c3a7:	48 8d 0d be e8 30 00 	lea    rcx,[rip+0x30e8be]        # 0x14038ac6c
   14007c3ae:	48 0f 44 d1          	cmove  rdx,rcx
   14007c3b2:	48 8b c8             	mov    rcx,rax
   14007c3b5:	e8 46 c3 fd ff       	call   0x140058700
   14007c3ba:	48 8b c8             	mov    rcx,rax
   14007c3bd:	e8 fe c5 fd ff       	call   0x1400589c0
   14007c3c2:	90                   	nop
   14007c3c3:	e9 d6 00 00 00       	jmp    0x14007c49e
   14007c3c8:	85 c0                	test   eax,eax
   14007c3ca:	74 12                	je     0x14007c3de
   14007c3cc:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
   14007c3d0:	8d 48 01             	lea    ecx,[rax+0x1]
   14007c3d3:	f0 0f b1 4a 08       	lock cmpxchg DWORD PTR [rdx+0x8],ecx
   14007c3d8:	74 63                	je     0x14007c43d
   14007c3da:	85 c0                	test   eax,eax
   14007c3dc:	75 f2                	jne    0x14007c3d0
   14007c3de:	48 8b 7d 8f          	mov    rdi,QWORD PTR [rbp-0x71]
   14007c3e2:	48 8b 5d 97          	mov    rbx,QWORD PTR [rbp-0x69]
   14007c3e6:	41 8b 4d 28          	mov    ecx,DWORD PTR [r13+0x28]
   14007c3ea:	83 e9 02             	sub    ecx,0x2
   14007c3ed:	74 60                	je     0x14007c44f
   14007c3ef:	83 e9 03             	sub    ecx,0x3
   14007c3f2:	74 5b                	je     0x14007c44f
   14007c3f4:	83 f9 01             	cmp    ecx,0x1
   14007c3f7:	0f 85 a1 00 00 00    	jne    0x14007c49e
   14007c3fd:	48 8b 4c 24 20       	mov    rcx,QWORD PTR [rsp+0x20]
   14007c402:	48 8b 49 18          	mov    rcx,QWORD PTR [rcx+0x18]
   14007c406:	48 83 c1 10          	add    rcx,0x10
   14007c40a:	48 8d 15 cf c0 2c 00 	lea    rdx,[rip+0x2cc0cf]        # 0x1403484e0
   14007c411:	e8 ea c2 fd ff       	call   0x140058700
   14007c416:	41 8b 55 4c          	mov    edx,DWORD PTR [r13+0x4c]
   14007c41a:	2b 57 4c             	sub    edx,DWORD PTR [rdi+0x4c]
   14007c41d:	48 8b c8             	mov    rcx,rax
   14007c420:	e8 eb aa fd ff       	call   0x140056f10
   14007c425:	48 8d 15 60 e4 30 00 	lea    rdx,[rip+0x30e460]        # 0x14038a88c
   14007c42c:	48 8b c8             	mov    rcx,rax
   14007c42f:	e8 cc c2 fd ff       	call   0x140058700
   14007c434:	48 8d 15 7d 4f 2d 00 	lea    rdx,[rip+0x2d4f7d]        # 0x1403513b8
   14007c43b:	eb 50                	jmp    0x14007c48d
   14007c43d:	49 8b 7d 70          	mov    rdi,QWORD PTR [r13+0x70]
   14007c441:	48 89 7d 8f          	mov    QWORD PTR [rbp-0x71],rdi
   14007c445:	49 8b 5d 78          	mov    rbx,QWORD PTR [r13+0x78]
   14007c449:	48 89 5d 97          	mov    QWORD PTR [rbp-0x69],rbx
   14007c44d:	eb 97                	jmp    0x14007c3e6
   14007c44f:	48 8b 4c 24 20       	mov    rcx,QWORD PTR [rsp+0x20]
   14007c454:	48 8b 49 18          	mov    rcx,QWORD PTR [rcx+0x18]
   14007c458:	48 8d 15 81 c0 2c 00 	lea    rdx,[rip+0x2cc081]        # 0x1403484e0
   14007c45f:	48 83 c1 10          	add    rcx,0x10
   14007c463:	e8 98 c2 fd ff       	call   0x140058700
   14007c468:	41 8b 55 4c          	mov    edx,DWORD PTR [r13+0x4c]
   14007c46c:	2b 57 4c             	sub    edx,DWORD PTR [rdi+0x4c]
   14007c46f:	48 8b c8             	mov    rcx,rax
   14007c472:	e8 99 aa fd ff       	call   0x140056f10
   14007c477:	48 8d 15 0e e4 30 00 	lea    rdx,[rip+0x30e40e]        # 0x14038a88c
   14007c47e:	48 8b c8             	mov    rcx,rax
   14007c481:	e8 7a c2 fd ff       	call   0x140058700
   14007c486:	48 8d 15 1f 4f 2d 00 	lea    rdx,[rip+0x2d4f1f]        # 0x1403513ac
   14007c48d:	48 8b c8             	mov    rcx,rax
   14007c490:	e8 6b c2 fd ff       	call   0x140058700
   14007c495:	48 8b c8             	mov    rcx,rax
   14007c498:	e8 23 c5 fd ff       	call   0x1400589c0
   14007c49d:	90                   	nop
   14007c49e:	48 85 db             	test   rbx,rbx
   14007c4a1:	0f 84 bf f7 ff ff    	je     0x14007bc66
   14007c4a7:	b8 ff ff ff ff       	mov    eax,0xffffffff
   14007c4ac:	f0 0f c1 43 08       	lock xadd DWORD PTR [rbx+0x8],eax
   14007c4b1:	83 f8 01             	cmp    eax,0x1
   14007c4b4:	0f 85 ac f7 ff ff    	jne    0x14007bc66
   14007c4ba:	48 8b 03             	mov    rax,QWORD PTR [rbx]
   14007c4bd:	48 8b cb             	mov    rcx,rbx
   14007c4c0:	ff 10                	call   QWORD PTR [rax]
   14007c4c2:	b8 ff ff ff ff       	mov    eax,0xffffffff
   14007c4c7:	f0 0f c1 43 0c       	lock xadd DWORD PTR [rbx+0xc],eax
   14007c4cc:	83 f8 01             	cmp    eax,0x1
   14007c4cf:	0f 85 91 f7 ff ff    	jne    0x14007bc66
   14007c4d5:	48 8b 03             	mov    rax,QWORD PTR [rbx]
   14007c4d8:	48 8b cb             	mov    rcx,rbx
   14007c4db:	ff 50 08             	call   QWORD PTR [rax+0x8]
   14007c4de:	48 8b 5c 24 20       	mov    rbx,QWORD PTR [rsp+0x20]
   14007c4e3:	e9 2a 08 00 00       	jmp    0x14007cd12
   14007c4e8:	49 8b 45 78          	mov    rax,QWORD PTR [r13+0x78]
   14007c4ec:	48 85 c0             	test   rax,rax
   14007c4ef:	0f 84 1d 08 00 00    	je     0x14007cd12
   14007c4f5:	83 78 08 00          	cmp    DWORD PTR [rax+0x8],0x0
   14007c4f9:	0f 84 13 08 00 00    	je     0x14007cd12
   14007c4ff:	41 83 7d 28 01       	cmp    DWORD PTR [r13+0x28],0x1
   14007c504:	0f 85 08 08 00 00    	jne    0x14007cd12
   14007c50a:	33 c0                	xor    eax,eax
   14007c50c:	0f 57 c9             	xorps  xmm1,xmm1
   14007c50f:	f3 0f 7f 4d a7       	movdqu XMMWORD PTR [rbp-0x59],xmm1
   14007c514:	48 89 45 b7          	mov    QWORD PTR [rbp-0x49],rax
   14007c518:	41 b7 01             	mov    r15b,0x1
   14007c51b:	49 8b 45 60          	mov    rax,QWORD PTR [r13+0x60]
   14007c51f:	48 8b 40 f0          	mov    rax,QWORD PTR [rax-0x10]
   14007c523:	8b 70 28             	mov    esi,DWORD PTR [rax+0x28]
   14007c526:	89 74 24 48          	mov    DWORD PTR [rsp+0x48],esi
   14007c52a:	49 8b 85 80 00 00 00 	mov    rax,QWORD PTR [r13+0x80]
   14007c531:	4c 8b 68 18          	mov    r13,QWORD PTR [rax+0x18]
   14007c535:	49 83 ed 24          	sub    r13,0x24
   14007c539:	4c 8b 60 18          	mov    r12,QWORD PTR [rax+0x18]
   14007c53d:	4c 8b 70 10          	mov    r14,QWORD PTR [rax+0x10]
   14007c541:	4d 3b f4             	cmp    r14,r12
   14007c544:	0f 84 73 03 00 00    	je     0x14007c8bd
   14007c54a:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
   14007c550:	8b 43 20             	mov    eax,DWORD PTR [rbx+0x20]
   14007c553:	41 39 46 20          	cmp    DWORD PTR [r14+0x20],eax
   14007c557:	74 3e                	je     0x14007c597
   14007c559:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14007c55d:	48 83 c1 10          	add    rcx,0x10
   14007c561:	48 8d 15 e0 e6 30 00 	lea    rdx,[rip+0x30e6e0]        # 0x14038ac48
   14007c568:	e8 93 c1 fd ff       	call   0x140058700
   14007c56d:	48 8d 15 dc 4d 2d 00 	lea    rdx,[rip+0x2d4ddc]        # 0x140351350
   14007c574:	48 8b c8             	mov    rcx,rax
   14007c577:	e8 84 c1 fd ff       	call   0x140058700
   14007c57c:	41 8b 56 20          	mov    edx,DWORD PTR [r14+0x20]
   14007c580:	48 8b c8             	mov    rcx,rax
   14007c583:	e8 88 a9 fd ff       	call   0x140056f10
   14007c588:	48 8b c8             	mov    rcx,rax
   14007c58b:	e8 30 c4 fd ff       	call   0x1400589c0
   14007c590:	41 8b 46 20          	mov    eax,DWORD PTR [r14+0x20]
   14007c594:	89 43 20             	mov    DWORD PTR [rbx+0x20],eax
   14007c597:	f3 41 0f 10 46 0c    	movss  xmm0,DWORD PTR [r14+0xc]
   14007c59d:	f3 0f 59 c7          	mulss  xmm0,xmm7
   14007c5a1:	f3 0f 2c f8          	cvttss2si edi,xmm0
   14007c5a5:	b8 39 8e e3 38       	mov    eax,0x38e38e39
   14007c5aa:	f7 ef                	imul   edi
   14007c5ac:	8b da                	mov    ebx,edx
   14007c5ae:	c1 fb 03             	sar    ebx,0x3
   14007c5b1:	8b c3                	mov    eax,ebx
   14007c5b3:	c1 e8 1f             	shr    eax,0x1f
   14007c5b6:	03 d8                	add    ebx,eax
   14007c5b8:	8d 04 db             	lea    eax,[rbx+rbx*8]
   14007c5bb:	c1 e0 02             	shl    eax,0x2
   14007c5be:	2b f8                	sub    edi,eax
   14007c5c0:	48 8b 4c 24 20       	mov    rcx,QWORD PTR [rsp+0x20]
   14007c5c5:	48 8b 49 18          	mov    rcx,QWORD PTR [rcx+0x18]
   14007c5c9:	48 83 c1 10          	add    rcx,0x10
   14007c5cd:	48 8d 15 0c bf 2c 00 	lea    rdx,[rip+0x2cbf0c]        # 0x1403484e0
   14007c5d4:	e8 27 c1 fd ff       	call   0x140058700
   14007c5d9:	45 84 ff             	test   r15b,r15b
   14007c5dc:	0f 84 57 01 00 00    	je     0x14007c739
   14007c5e2:	8b 54 24 2c          	mov    edx,DWORD PTR [rsp+0x2c]
   14007c5e6:	48 8b c8             	mov    rcx,rax
   14007c5e9:	e8 22 a9 fd ff       	call   0x140056f10
   14007c5ee:	48 8b c8             	mov    rcx,rax
   14007c5f1:	48 8d 15 d4 e5 30 00 	lea    rdx,[rip+0x30e5d4]        # 0x14038abcc
   14007c5f8:	e8 03 c1 fd ff       	call   0x140058700
   14007c5fd:	8b 54 24 30          	mov    edx,DWORD PTR [rsp+0x30]
   14007c601:	48 8b c8             	mov    rcx,rax
   14007c604:	e8 07 a9 fd ff       	call   0x140056f10
   14007c609:	48 8d 15 78 e2 30 00 	lea    rdx,[rip+0x30e278]        # 0x14038a888
   14007c610:	48 8b c8             	mov    rcx,rax
   14007c613:	e8 e8 c0 fd ff       	call   0x140058700
   14007c618:	48 8b c8             	mov    rcx,rax
   14007c61b:	e8 10 0b 00 00       	call   0x14007d130
   14007c620:	4c 8b c0             	mov    r8,rax
   14007c623:	4c 8b 7d 8f          	mov    r15,QWORD PTR [rbp-0x71]
   14007c627:	41 8b 57 38          	mov    edx,DWORD PTR [r15+0x38]
   14007c62b:	83 c2 10             	add    edx,0x10
   14007c62e:	75 07                	jne    0x14007c637
   14007c630:	ba 30 00 00 00       	mov    edx,0x30
   14007c635:	eb 28                	jmp    0x14007c65f
   14007c637:	83 fa 09             	cmp    edx,0x9
   14007c63a:	77 06                	ja     0x14007c642
   14007c63c:	66 83 c2 30          	add    dx,0x30
   14007c640:	eb 1d                	jmp    0x14007c65f
   14007c642:	83 fa 24             	cmp    edx,0x24
   14007c645:	73 06                	jae    0x14007c64d
   14007c647:	66 83 c2 37          	add    dx,0x37
   14007c64b:	eb 12                	jmp    0x14007c65f
   14007c64d:	8d 4a 3d             	lea    ecx,[rdx+0x3d]
   14007c650:	b8 7a 00 00 00       	mov    eax,0x7a
   14007c655:	83 fa 3e             	cmp    edx,0x3e
   14007c658:	66 0f 42 c1          	cmovb  ax,cx
   14007c65c:	0f b7 d0             	movzx  edx,ax
   14007c65f:	49 8b c8             	mov    rcx,r8
   14007c662:	e8 d9 07 00 00       	call   0x14007ce40
   14007c667:	4c 8b c0             	mov    r8,rax
   14007c66a:	41 8b 57 3c          	mov    edx,DWORD PTR [r15+0x3c]
   14007c66e:	85 d2                	test   edx,edx
   14007c670:	75 07                	jne    0x14007c679
   14007c672:	ba 30 00 00 00       	mov    edx,0x30
   14007c677:	eb 1d                	jmp    0x14007c696
   14007c679:	83 fa 09             	cmp    edx,0x9
   14007c67c:	77 06                	ja     0x14007c684
   14007c67e:	66 83 c2 30          	add    dx,0x30
   14007c682:	eb 12                	jmp    0x14007c696
   14007c684:	8d 4a 37             	lea    ecx,[rdx+0x37]
   14007c687:	b8 5a 00 00 00       	mov    eax,0x5a
   14007c68c:	83 fa 24             	cmp    edx,0x24
   14007c68f:	66 0f 42 c1          	cmovb  ax,cx
   14007c693:	0f b7 d0             	movzx  edx,ax
   14007c696:	49 8b c8             	mov    rcx,r8
   14007c699:	e8 a2 07 00 00       	call   0x14007ce40
   14007c69e:	4c 8b c0             	mov    r8,rax
   14007c6a1:	85 db                	test   ebx,ebx
   14007c6a3:	75 07                	jne    0x14007c6ac
   14007c6a5:	bb 30 00 00 00       	mov    ebx,0x30
   14007c6aa:	eb 1d                	jmp    0x14007c6c9
   14007c6ac:	83 fb 09             	cmp    ebx,0x9
   14007c6af:	77 06                	ja     0x14007c6b7
   14007c6b1:	66 83 c3 30          	add    bx,0x30
   14007c6b5:	eb 12                	jmp    0x14007c6c9
   14007c6b7:	8d 4b 37             	lea    ecx,[rbx+0x37]
   14007c6ba:	b8 5a 00 00 00       	mov    eax,0x5a
   14007c6bf:	83 fb 24             	cmp    ebx,0x24
   14007c6c2:	66 0f 42 c1          	cmovb  ax,cx
   14007c6c6:	0f b7 d8             	movzx  ebx,ax
   14007c6c9:	0f b7 d3             	movzx  edx,bx
   14007c6cc:	49 8b c8             	mov    rcx,r8
   14007c6cf:	e8 6c 07 00 00       	call   0x14007ce40
   14007c6d4:	4c 8b c0             	mov    r8,rax
   14007c6d7:	85 ff                	test   edi,edi
   14007c6d9:	75 07                	jne    0x14007c6e2
   14007c6db:	bf 30 00 00 00       	mov    edi,0x30
   14007c6e0:	eb 1d                	jmp    0x14007c6ff
   14007c6e2:	83 ff 09             	cmp    edi,0x9
   14007c6e5:	77 06                	ja     0x14007c6ed
   14007c6e7:	66 83 c7 30          	add    di,0x30
   14007c6eb:	eb 12                	jmp    0x14007c6ff
   14007c6ed:	8d 4f 37             	lea    ecx,[rdi+0x37]
   14007c6f0:	b8 5a 00 00 00       	mov    eax,0x5a
   14007c6f5:	83 ff 24             	cmp    edi,0x24
   14007c6f8:	66 0f 42 c1          	cmovb  ax,cx
   14007c6fc:	0f b7 f8             	movzx  edi,ax
   14007c6ff:	0f b7 d7             	movzx  edx,di
   14007c702:	49 8b c8             	mov    rcx,r8
   14007c705:	e8 36 07 00 00       	call   0x14007ce40
   14007c70a:	48 8d 15 df 4c 2d 00 	lea    rdx,[rip+0x2d4cdf]        # 0x1403513f0
   14007c711:	41 83 7f 30 01       	cmp    DWORD PTR [r15+0x30],0x1
   14007c716:	48 8d 0d 4f e5 30 00 	lea    rcx,[rip+0x30e54f]        # 0x14038ac6c
   14007c71d:	48 0f 44 d1          	cmove  rdx,rcx
   14007c721:	48 8b c8             	mov    rcx,rax
   14007c724:	e8 d7 bf fd ff       	call   0x140058700
   14007c729:	48 8b c8             	mov    rcx,rax
   14007c72c:	e8 8f c2 fd ff       	call   0x1400589c0
   14007c731:	45 32 ff             	xor    r15b,r15b
   14007c734:	e9 72 01 00 00       	jmp    0x14007c8ab
   14007c739:	41 8b 16             	mov    edx,DWORD PTR [r14]
   14007c73c:	48 8b 4d 8f          	mov    rcx,QWORD PTR [rbp-0x71]
   14007c740:	2b 51 4c             	sub    edx,DWORD PTR [rcx+0x4c]
   14007c743:	48 8b c8             	mov    rcx,rax
   14007c746:	e8 c5 a7 fd ff       	call   0x140056f10
   14007c74b:	48 8d 15 3a e1 30 00 	lea    rdx,[rip+0x30e13a]        # 0x14038a88c
   14007c752:	48 8b c8             	mov    rcx,rax
   14007c755:	e8 a6 bf fd ff       	call   0x140058700
   14007c75a:	41 80 7e 1c 00       	cmp    BYTE PTR [r14+0x1c],0x0
   14007c75f:	74 13                	je     0x14007c774
   14007c761:	4d 3b ee             	cmp    r13,r14
   14007c764:	75 05                	jne    0x14007c76b
   14007c766:	83 fe 06             	cmp    esi,0x6
   14007c769:	74 09                	je     0x14007c774
   14007c76b:	48 8d 15 3a 4c 2d 00 	lea    rdx,[rip+0x2d4c3a]        # 0x1403513ac
   14007c772:	eb 07                	jmp    0x14007c77b
   14007c774:	48 8d 15 3d 4c 2d 00 	lea    rdx,[rip+0x2d4c3d]        # 0x1403513b8
   14007c77b:	48 8b c8             	mov    rcx,rax
   14007c77e:	e8 7d bf fd ff       	call   0x140058700
   14007c783:	48 8b f0             	mov    rsi,rax
   14007c786:	f3 41 0f 10 46 04    	movss  xmm0,DWORD PTR [r14+0x4]
   14007c78c:	f3 0f 59 c7          	mulss  xmm0,xmm7
   14007c790:	e8 ef 10 23 00       	call   0x1402ad884
   14007c795:	f3 0f 2c d0          	cvttss2si edx,xmm0
   14007c799:	83 c2 10             	add    edx,0x10
   14007c79c:	75 07                	jne    0x14007c7a5
   14007c79e:	ba 30 00 00 00       	mov    edx,0x30
   14007c7a3:	eb 28                	jmp    0x14007c7cd
   14007c7a5:	83 fa 09             	cmp    edx,0x9
   14007c7a8:	77 06                	ja     0x14007c7b0
   14007c7aa:	66 83 c2 30          	add    dx,0x30
   14007c7ae:	eb 1d                	jmp    0x14007c7cd
   14007c7b0:	83 fa 24             	cmp    edx,0x24
   14007c7b3:	73 06                	jae    0x14007c7bb
   14007c7b5:	66 83 c2 37          	add    dx,0x37
   14007c7b9:	eb 12                	jmp    0x14007c7cd
   14007c7bb:	8d 4a 3d             	lea    ecx,[rdx+0x3d]
   14007c7be:	b8 7a 00 00 00       	mov    eax,0x7a
   14007c7c3:	83 fa 3e             	cmp    edx,0x3e
   14007c7c6:	66 0f 42 c1          	cmovb  ax,cx
   14007c7ca:	0f b7 d0             	movzx  edx,ax
   14007c7cd:	48 8b ce             	mov    rcx,rsi
   14007c7d0:	e8 6b 06 00 00       	call   0x14007ce40
   14007c7d5:	48 8b f0             	mov    rsi,rax
   14007c7d8:	f3 41 0f 10 46 08    	movss  xmm0,DWORD PTR [r14+0x8]
   14007c7de:	f3 0f 59 c7          	mulss  xmm0,xmm7
   14007c7e2:	e8 9d 10 23 00       	call   0x1402ad884
   14007c7e7:	0f 28 f0             	movaps xmm6,xmm0
   14007c7ea:	f3 41 0f 10 46 04    	movss  xmm0,DWORD PTR [r14+0x4]
   14007c7f0:	f3 0f 59 c7          	mulss  xmm0,xmm7
   14007c7f4:	e8 8b 10 23 00       	call   0x1402ad884
   14007c7f9:	f3 0f 5c f0          	subss  xmm6,xmm0
   14007c7fd:	f3 48 0f 2c d6       	cvttss2si rdx,xmm6
   14007c802:	85 d2                	test   edx,edx
   14007c804:	75 07                	jne    0x14007c80d
   14007c806:	ba 30 00 00 00       	mov    edx,0x30
   14007c80b:	eb 1d                	jmp    0x14007c82a
   14007c80d:	83 fa 09             	cmp    edx,0x9
   14007c810:	77 06                	ja     0x14007c818
   14007c812:	66 83 c2 30          	add    dx,0x30
   14007c816:	eb 12                	jmp    0x14007c82a
   14007c818:	8d 4a 37             	lea    ecx,[rdx+0x37]
   14007c81b:	b8 5a 00 00 00       	mov    eax,0x5a
   14007c820:	83 fa 24             	cmp    edx,0x24
   14007c823:	66 0f 42 c1          	cmovb  ax,cx
   14007c827:	0f b7 d0             	movzx  edx,ax
   14007c82a:	48 8b ce             	mov    rcx,rsi
   14007c82d:	e8 0e 06 00 00       	call   0x14007ce40
   14007c832:	4c 8b c0             	mov    r8,rax
   14007c835:	be 30 00 00 00       	mov    esi,0x30
   14007c83a:	85 db                	test   ebx,ebx
   14007c83c:	75 05                	jne    0x14007c843
   14007c83e:	0f b7 de             	movzx  ebx,si
   14007c841:	eb 1d                	jmp    0x14007c860
   14007c843:	83 fb 09             	cmp    ebx,0x9
   14007c846:	77 06                	ja     0x14007c84e
   14007c848:	66 83 c3 30          	add    bx,0x30
   14007c84c:	eb 12                	jmp    0x14007c860
   14007c84e:	8d 4b 37             	lea    ecx,[rbx+0x37]
   14007c851:	b8 5a 00 00 00       	mov    eax,0x5a
   14007c856:	83 fb 24             	cmp    ebx,0x24
   14007c859:	66 0f 42 c1          	cmovb  ax,cx
   14007c85d:	0f b7 d8             	movzx  ebx,ax
   14007c860:	0f b7 d3             	movzx  edx,bx
   14007c863:	49 8b c8             	mov    rcx,r8
   14007c866:	e8 d5 05 00 00       	call   0x14007ce40
   14007c86b:	4c 8b c0             	mov    r8,rax
   14007c86e:	85 ff                	test   edi,edi
   14007c870:	75 05                	jne    0x14007c877
   14007c872:	0f b7 fe             	movzx  edi,si
   14007c875:	eb 1d                	jmp    0x14007c894
   14007c877:	83 ff 09             	cmp    edi,0x9
   14007c87a:	77 06                	ja     0x14007c882
   14007c87c:	66 83 c7 30          	add    di,0x30
   14007c880:	eb 12                	jmp    0x14007c894
   14007c882:	8d 4f 37             	lea    ecx,[rdi+0x37]
   14007c885:	b8 5a 00 00 00       	mov    eax,0x5a
   14007c88a:	83 ff 24             	cmp    edi,0x24
   14007c88d:	66 0f 42 c1          	cmovb  ax,cx
   14007c891:	0f b7 f8             	movzx  edi,ax
   14007c894:	0f b7 d7             	movzx  edx,di
   14007c897:	49 8b c8             	mov    rcx,r8
   14007c89a:	e8 a1 05 00 00       	call   0x14007ce40
   14007c89f:	48 8b c8             	mov    rcx,rax
   14007c8a2:	e8 19 c1 fd ff       	call   0x1400589c0
   14007c8a7:	8b 74 24 48          	mov    esi,DWORD PTR [rsp+0x48]
   14007c8ab:	49 83 c6 24          	add    r14,0x24
   14007c8af:	4d 3b f4             	cmp    r14,r12
   14007c8b2:	48 8b 5c 24 20       	mov    rbx,QWORD PTR [rsp+0x20]
   14007c8b7:	0f 85 93 fc ff ff    	jne    0x14007c550
   14007c8bd:	48 8d 4d a7          	lea    rcx,[rbp-0x59]
   14007c8c1:	e8 9a 05 fd ff       	call   0x14004ce60
   14007c8c6:	4c 8b 6d 8f          	mov    r13,QWORD PTR [rbp-0x71]
   14007c8ca:	e9 39 04 00 00       	jmp    0x14007cd08
   14007c8cf:	41 83 7d 28 01       	cmp    DWORD PTR [r13+0x28],0x1
   14007c8d4:	0f 85 38 04 00 00    	jne    0x14007cd12
   14007c8da:	41 8b 7d 40          	mov    edi,DWORD PTR [r13+0x40]
   14007c8de:	b8 39 8e e3 38       	mov    eax,0x38e38e39
   14007c8e3:	f7 ef                	imul   edi
   14007c8e5:	8b da                	mov    ebx,edx
   14007c8e7:	c1 fb 03             	sar    ebx,0x3
   14007c8ea:	8b c3                	mov    eax,ebx
   14007c8ec:	c1 e8 1f             	shr    eax,0x1f
   14007c8ef:	03 d8                	add    ebx,eax
   14007c8f1:	8d 04 db             	lea    eax,[rbx+rbx*8]
   14007c8f4:	c1 e0 02             	shl    eax,0x2
   14007c8f7:	2b f8                	sub    edi,eax
   14007c8f9:	41 8b 4d 30          	mov    ecx,DWORD PTR [r13+0x30]
   14007c8fd:	83 e9 04             	sub    ecx,0x4
   14007c900:	74 13                	je     0x14007c915
   14007c902:	83 f9 01             	cmp    ecx,0x1
   14007c905:	74 07                	je     0x14007c90e
   14007c907:	be 4e 00 00 00       	mov    esi,0x4e
   14007c90c:	eb 0c                	jmp    0x14007c91a
   14007c90e:	be 5a 00 00 00       	mov    esi,0x5a
   14007c913:	eb 05                	jmp    0x14007c91a
   14007c915:	be 59 00 00 00       	mov    esi,0x59
   14007c91a:	48 8b 4c 24 20       	mov    rcx,QWORD PTR [rsp+0x20]
   14007c91f:	48 8b 49 18          	mov    rcx,QWORD PTR [rcx+0x18]
   14007c923:	48 83 c1 10          	add    rcx,0x10
   14007c927:	48 8d 15 b2 bb 2c 00 	lea    rdx,[rip+0x2cbbb2]        # 0x1403484e0
   14007c92e:	e8 cd bd fd ff       	call   0x140058700
   14007c933:	41 8b d7             	mov    edx,r15d
   14007c936:	48 8b c8             	mov    rcx,rax
   14007c939:	e8 d2 a5 fd ff       	call   0x140056f10
   14007c93e:	48 8b c8             	mov    rcx,rax
   14007c941:	48 8d 15 84 e2 30 00 	lea    rdx,[rip+0x30e284]        # 0x14038abcc
   14007c948:	e8 b3 bd fd ff       	call   0x140058700
   14007c94d:	41 8b d4             	mov    edx,r12d
   14007c950:	48 8b c8             	mov    rcx,rax
   14007c953:	e8 b8 a5 fd ff       	call   0x140056f10
   14007c958:	48 8d 15 29 df 30 00 	lea    rdx,[rip+0x30df29]        # 0x14038a888
   14007c95f:	48 8b c8             	mov    rcx,rax
   14007c962:	e8 99 bd fd ff       	call   0x140058700
   14007c967:	48 8b c8             	mov    rcx,rax
   14007c96a:	48 8d 15 4b c3 2c 00 	lea    rdx,[rip+0x2cc34b]        # 0x140348cbc
   14007c971:	e8 8a bd fd ff       	call   0x140058700
   14007c976:	4c 8b c0             	mov    r8,rax
   14007c979:	41 8b 55 38          	mov    edx,DWORD PTR [r13+0x38]
   14007c97d:	83 c2 10             	add    edx,0x10
   14007c980:	75 0c                	jne    0x14007c98e
   14007c982:	41 bf 30 00 00 00    	mov    r15d,0x30
   14007c988:	41 0f b7 d7          	movzx  edx,r15w
   14007c98c:	eb 2e                	jmp    0x14007c9bc
   14007c98e:	83 fa 09             	cmp    edx,0x9
   14007c991:	77 06                	ja     0x14007c999
   14007c993:	66 83 c2 30          	add    dx,0x30
   14007c997:	eb 1d                	jmp    0x14007c9b6
   14007c999:	83 fa 24             	cmp    edx,0x24
   14007c99c:	73 06                	jae    0x14007c9a4
   14007c99e:	66 83 c2 37          	add    dx,0x37
   14007c9a2:	eb 12                	jmp    0x14007c9b6
   14007c9a4:	8d 4a 3d             	lea    ecx,[rdx+0x3d]
   14007c9a7:	b8 7a 00 00 00       	mov    eax,0x7a
   14007c9ac:	83 fa 3e             	cmp    edx,0x3e
   14007c9af:	66 0f 42 c1          	cmovb  ax,cx
   14007c9b3:	0f b7 d0             	movzx  edx,ax
   14007c9b6:	41 bf 30 00 00 00    	mov    r15d,0x30
   14007c9bc:	49 8b c8             	mov    rcx,r8
   14007c9bf:	e8 7c 04 00 00       	call   0x14007ce40
   14007c9c4:	4c 8b c0             	mov    r8,rax
   14007c9c7:	41 8b 55 3c          	mov    edx,DWORD PTR [r13+0x3c]
   14007c9cb:	41 bc 5a 00 00 00    	mov    r12d,0x5a
   14007c9d1:	85 d2                	test   edx,edx
   14007c9d3:	75 06                	jne    0x14007c9db
   14007c9d5:	41 0f b7 d7          	movzx  edx,r15w
   14007c9d9:	eb 1c                	jmp    0x14007c9f7
   14007c9db:	83 fa 09             	cmp    edx,0x9
   14007c9de:	77 06                	ja     0x14007c9e6
   14007c9e0:	66 83 c2 30          	add    dx,0x30
   14007c9e4:	eb 11                	jmp    0x14007c9f7
   14007c9e6:	8d 4a 37             	lea    ecx,[rdx+0x37]
   14007c9e9:	41 0f b7 c4          	movzx  eax,r12w
   14007c9ed:	83 fa 24             	cmp    edx,0x24
   14007c9f0:	66 0f 42 c1          	cmovb  ax,cx
   14007c9f4:	0f b7 d0             	movzx  edx,ax
   14007c9f7:	49 8b c8             	mov    rcx,r8
   14007c9fa:	e8 41 04 00 00       	call   0x14007ce40
   14007c9ff:	4c 8b c0             	mov    r8,rax
   14007ca02:	85 db                	test   ebx,ebx
   14007ca04:	75 06                	jne    0x14007ca0c
   14007ca06:	41 0f b7 df          	movzx  ebx,r15w
   14007ca0a:	eb 1c                	jmp    0x14007ca28
   14007ca0c:	83 fb 09             	cmp    ebx,0x9
   14007ca0f:	77 06                	ja     0x14007ca17
   14007ca11:	66 83 c3 30          	add    bx,0x30
   14007ca15:	eb 11                	jmp    0x14007ca28
   14007ca17:	8d 4b 37             	lea    ecx,[rbx+0x37]
   14007ca1a:	41 0f b7 c4          	movzx  eax,r12w
   14007ca1e:	83 fb 24             	cmp    ebx,0x24
   14007ca21:	66 0f 42 c1          	cmovb  ax,cx
   14007ca25:	0f b7 d8             	movzx  ebx,ax
   14007ca28:	0f b7 d3             	movzx  edx,bx
   14007ca2b:	49 8b c8             	mov    rcx,r8
   14007ca2e:	e8 0d 04 00 00       	call   0x14007ce40
   14007ca33:	4c 8b c0             	mov    r8,rax
   14007ca36:	85 ff                	test   edi,edi
   14007ca38:	75 06                	jne    0x14007ca40
   14007ca3a:	41 0f b7 ff          	movzx  edi,r15w
   14007ca3e:	eb 1c                	jmp    0x14007ca5c
   14007ca40:	83 ff 09             	cmp    edi,0x9
   14007ca43:	77 06                	ja     0x14007ca4b
   14007ca45:	66 83 c7 30          	add    di,0x30
   14007ca49:	eb 11                	jmp    0x14007ca5c
   14007ca4b:	8d 4f 37             	lea    ecx,[rdi+0x37]
   14007ca4e:	41 0f b7 c4          	movzx  eax,r12w
   14007ca52:	83 ff 24             	cmp    edi,0x24
   14007ca55:	66 0f 42 c1          	cmovb  ax,cx
   14007ca59:	0f b7 f8             	movzx  edi,ax
   14007ca5c:	0f b7 d7             	movzx  edx,di
   14007ca5f:	49 8b c8             	mov    rcx,r8
   14007ca62:	e8 d9 03 00 00       	call   0x14007ce40
   14007ca67:	4c 8b c0             	mov    r8,rax
   14007ca6a:	41 8b 4d 34          	mov    ecx,DWORD PTR [r13+0x34]
   14007ca6e:	e8 8d e5 fc ff       	call   0x14004b000
   14007ca73:	8b d0                	mov    edx,eax
   14007ca75:	85 c0                	test   eax,eax
   14007ca77:	75 06                	jne    0x14007ca7f
   14007ca79:	41 0f b7 d7          	movzx  edx,r15w
   14007ca7d:	eb 1c                	jmp    0x14007ca9b
   14007ca7f:	83 fa 09             	cmp    edx,0x9
   14007ca82:	77 06                	ja     0x14007ca8a
   14007ca84:	66 83 c2 30          	add    dx,0x30
   14007ca88:	eb 11                	jmp    0x14007ca9b
   14007ca8a:	8d 48 37             	lea    ecx,[rax+0x37]
   14007ca8d:	41 0f b7 c4          	movzx  eax,r12w
   14007ca91:	83 fa 24             	cmp    edx,0x24
   14007ca94:	66 0f 42 c1          	cmovb  ax,cx
   14007ca98:	0f b7 d0             	movzx  edx,ax
   14007ca9b:	49 8b c8             	mov    rcx,r8
   14007ca9e:	e8 9d 03 00 00       	call   0x14007ce40
   14007caa3:	48 8b c8             	mov    rcx,rax
   14007caa6:	0f b7 d6             	movzx  edx,si
   14007caa9:	e8 92 03 00 00       	call   0x14007ce40
   14007caae:	48 8b c8             	mov    rcx,rax
   14007cab1:	ba 2c 00 00 00       	mov    edx,0x2c
   14007cab6:	e8 85 03 00 00       	call   0x14007ce40
   14007cabb:	41 8b 55 44          	mov    edx,DWORD PTR [r13+0x44]
   14007cabf:	48 8b 5c 24 20       	mov    rbx,QWORD PTR [rsp+0x20]
   14007cac4:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14007cac8:	48 83 c1 10          	add    rcx,0x10
   14007cacc:	81 fa ff ff ff 7f    	cmp    edx,0x7fffffff
   14007cad2:	75 0e                	jne    0x14007cae2
   14007cad4:	48 8d 15 99 e1 30 00 	lea    rdx,[rip+0x30e199]        # 0x14038ac74
   14007cadb:	e8 20 bc fd ff       	call   0x140058700
   14007cae0:	eb 05                	jmp    0x14007cae7
   14007cae2:	e8 29 a4 fd ff       	call   0x140056f10
   14007cae7:	48 8b c8             	mov    rcx,rax
   14007caea:	e8 d1 be fd ff       	call   0x1400589c0
   14007caef:	4d 8b 7d 58          	mov    r15,QWORD PTR [r13+0x58]
   14007caf3:	4d 8b 65 60          	mov    r12,QWORD PTR [r13+0x60]
   14007caf7:	4d 3b fc             	cmp    r15,r12
   14007cafa:	0f 84 0d 02 00 00    	je     0x14007cd0d
   14007cb00:	49 8b 47 08          	mov    rax,QWORD PTR [r15+0x8]
   14007cb04:	48 85 c0             	test   rax,rax
   14007cb07:	74 04                	je     0x14007cb0d
   14007cb09:	f0 ff 40 08          	lock inc DWORD PTR [rax+0x8]
   14007cb0d:	4d 8b 37             	mov    r14,QWORD PTR [r15]
   14007cb10:	4c 89 75 cf          	mov    QWORD PTR [rbp-0x31],r14
   14007cb14:	49 8b 7f 08          	mov    rdi,QWORD PTR [r15+0x8]
   14007cb18:	48 89 7d d7          	mov    QWORD PTR [rbp-0x29],rdi
   14007cb1c:	8b 43 20             	mov    eax,DWORD PTR [rbx+0x20]
   14007cb1f:	41 39 46 50          	cmp    DWORD PTR [r14+0x50],eax
   14007cb23:	74 45                	je     0x14007cb6a
   14007cb25:	41 83 7d 44 00       	cmp    DWORD PTR [r13+0x44],0x0
   14007cb2a:	75 3e                	jne    0x14007cb6a
   14007cb2c:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14007cb30:	48 83 c1 10          	add    rcx,0x10
   14007cb34:	48 8d 15 0d e1 30 00 	lea    rdx,[rip+0x30e10d]        # 0x14038ac48
   14007cb3b:	e8 c0 bb fd ff       	call   0x140058700
   14007cb40:	48 8d 15 09 48 2d 00 	lea    rdx,[rip+0x2d4809]        # 0x140351350
   14007cb47:	48 8b c8             	mov    rcx,rax
   14007cb4a:	e8 b1 bb fd ff       	call   0x140058700
   14007cb4f:	41 8b 56 50          	mov    edx,DWORD PTR [r14+0x50]
   14007cb53:	48 8b c8             	mov    rcx,rax
   14007cb56:	e8 b5 a3 fd ff       	call   0x140056f10
   14007cb5b:	48 8b c8             	mov    rcx,rax
   14007cb5e:	e8 5d be fd ff       	call   0x1400589c0
   14007cb63:	41 8b 46 50          	mov    eax,DWORD PTR [r14+0x50]
   14007cb67:	89 43 20             	mov    DWORD PTR [rbx+0x20],eax
   14007cb6a:	41 8b 76 40          	mov    esi,DWORD PTR [r14+0x40]
   14007cb6e:	b8 39 8e e3 38       	mov    eax,0x38e38e39
   14007cb73:	f7 ee                	imul   esi
   14007cb75:	8b da                	mov    ebx,edx
   14007cb77:	c1 fb 03             	sar    ebx,0x3
   14007cb7a:	8b c3                	mov    eax,ebx
   14007cb7c:	c1 e8 1f             	shr    eax,0x1f
   14007cb7f:	03 d8                	add    ebx,eax
   14007cb81:	8d 04 db             	lea    eax,[rbx+rbx*8]
   14007cb84:	c1 e0 02             	shl    eax,0x2
   14007cb87:	2b f0                	sub    esi,eax
   14007cb89:	48 8b 4c 24 20       	mov    rcx,QWORD PTR [rsp+0x20]
   14007cb8e:	48 8b 49 18          	mov    rcx,QWORD PTR [rcx+0x18]
   14007cb92:	48 83 c1 10          	add    rcx,0x10
   14007cb96:	48 8d 15 43 b9 2c 00 	lea    rdx,[rip+0x2cb943]        # 0x1403484e0
   14007cb9d:	e8 5e bb fd ff       	call   0x140058700
   14007cba2:	41 8b 56 4c          	mov    edx,DWORD PTR [r14+0x4c]
   14007cba6:	41 2b 55 4c          	sub    edx,DWORD PTR [r13+0x4c]
   14007cbaa:	48 8b c8             	mov    rcx,rax
   14007cbad:	e8 5e a3 fd ff       	call   0x140056f10
   14007cbb2:	48 8d 15 d3 dc 30 00 	lea    rdx,[rip+0x30dcd3]        # 0x14038a88c
   14007cbb9:	48 8b c8             	mov    rcx,rax
   14007cbbc:	e8 3f bb fd ff       	call   0x140058700
   14007cbc1:	48 8b c8             	mov    rcx,rax
   14007cbc4:	48 8d 15 ed 47 2d 00 	lea    rdx,[rip+0x2d47ed]        # 0x1403513b8
   14007cbcb:	e8 30 bb fd ff       	call   0x140058700
   14007cbd0:	4c 8b c0             	mov    r8,rax
   14007cbd3:	41 8b 56 38          	mov    edx,DWORD PTR [r14+0x38]
   14007cbd7:	83 c2 10             	add    edx,0x10
   14007cbda:	75 07                	jne    0x14007cbe3
   14007cbdc:	ba 30 00 00 00       	mov    edx,0x30
   14007cbe1:	eb 28                	jmp    0x14007cc0b
   14007cbe3:	83 fa 09             	cmp    edx,0x9
   14007cbe6:	77 06                	ja     0x14007cbee
   14007cbe8:	66 83 c2 30          	add    dx,0x30
   14007cbec:	eb 1d                	jmp    0x14007cc0b
   14007cbee:	83 fa 24             	cmp    edx,0x24
   14007cbf1:	73 06                	jae    0x14007cbf9
   14007cbf3:	66 83 c2 37          	add    dx,0x37
   14007cbf7:	eb 12                	jmp    0x14007cc0b
   14007cbf9:	8d 4a 3d             	lea    ecx,[rdx+0x3d]
   14007cbfc:	b8 7a 00 00 00       	mov    eax,0x7a
   14007cc01:	83 fa 3e             	cmp    edx,0x3e
   14007cc04:	66 0f 42 c1          	cmovb  ax,cx
   14007cc08:	0f b7 d0             	movzx  edx,ax
   14007cc0b:	49 8b c8             	mov    rcx,r8
   14007cc0e:	e8 2d 02 00 00       	call   0x14007ce40
   14007cc13:	4c 8b c0             	mov    r8,rax
   14007cc16:	41 8b 56 3c          	mov    edx,DWORD PTR [r14+0x3c]
   14007cc1a:	41 be 30 00 00 00    	mov    r14d,0x30
   14007cc20:	85 d2                	test   edx,edx
   14007cc22:	75 06                	jne    0x14007cc2a
   14007cc24:	41 0f b7 d6          	movzx  edx,r14w
   14007cc28:	eb 1d                	jmp    0x14007cc47
   14007cc2a:	83 fa 09             	cmp    edx,0x9
   14007cc2d:	77 06                	ja     0x14007cc35
   14007cc2f:	66 83 c2 30          	add    dx,0x30
   14007cc33:	eb 12                	jmp    0x14007cc47
   14007cc35:	8d 4a 37             	lea    ecx,[rdx+0x37]
   14007cc38:	b8 5a 00 00 00       	mov    eax,0x5a
   14007cc3d:	83 fa 24             	cmp    edx,0x24
   14007cc40:	66 0f 42 c1          	cmovb  ax,cx
   14007cc44:	0f b7 d0             	movzx  edx,ax
   14007cc47:	49 8b c8             	mov    rcx,r8
   14007cc4a:	e8 f1 01 00 00       	call   0x14007ce40
   14007cc4f:	4c 8b c0             	mov    r8,rax
   14007cc52:	85 db                	test   ebx,ebx
   14007cc54:	75 06                	jne    0x14007cc5c
   14007cc56:	41 0f b7 de          	movzx  ebx,r14w
   14007cc5a:	eb 1d                	jmp    0x14007cc79
   14007cc5c:	83 fb 09             	cmp    ebx,0x9
   14007cc5f:	77 06                	ja     0x14007cc67
   14007cc61:	66 83 c3 30          	add    bx,0x30
   14007cc65:	eb 12                	jmp    0x14007cc79
   14007cc67:	8d 4b 37             	lea    ecx,[rbx+0x37]
   14007cc6a:	b8 5a 00 00 00       	mov    eax,0x5a
   14007cc6f:	83 fb 24             	cmp    ebx,0x24
   14007cc72:	66 0f 42 c1          	cmovb  ax,cx
   14007cc76:	0f b7 d8             	movzx  ebx,ax
   14007cc79:	0f b7 d3             	movzx  edx,bx
   14007cc7c:	49 8b c8             	mov    rcx,r8
   14007cc7f:	e8 bc 01 00 00       	call   0x14007ce40
   14007cc84:	4c 8b c0             	mov    r8,rax
   14007cc87:	85 f6                	test   esi,esi
   14007cc89:	75 06                	jne    0x14007cc91
   14007cc8b:	41 0f b7 f6          	movzx  esi,r14w
   14007cc8f:	eb 1d                	jmp    0x14007ccae
   14007cc91:	83 fe 09             	cmp    esi,0x9
   14007cc94:	77 06                	ja     0x14007cc9c
   14007cc96:	66 83 c6 30          	add    si,0x30
   14007cc9a:	eb 12                	jmp    0x14007ccae
   14007cc9c:	8d 4e 37             	lea    ecx,[rsi+0x37]
   14007cc9f:	b8 5a 00 00 00       	mov    eax,0x5a
   14007cca4:	83 fe 24             	cmp    esi,0x24
   14007cca7:	66 0f 42 c1          	cmovb  ax,cx
   14007ccab:	0f b7 f0             	movzx  esi,ax
   14007ccae:	0f b7 d6             	movzx  edx,si
   14007ccb1:	49 8b c8             	mov    rcx,r8
   14007ccb4:	e8 87 01 00 00       	call   0x14007ce40
   14007ccb9:	48 8b c8             	mov    rcx,rax
   14007ccbc:	e8 ff bc fd ff       	call   0x1400589c0
   14007ccc1:	90                   	nop
   14007ccc2:	48 85 ff             	test   rdi,rdi
   14007ccc5:	74 2f                	je     0x14007ccf6
   14007ccc7:	b8 ff ff ff ff       	mov    eax,0xffffffff
   14007cccc:	f0 0f c1 47 08       	lock xadd DWORD PTR [rdi+0x8],eax
   14007ccd1:	83 f8 01             	cmp    eax,0x1
   14007ccd4:	75 20                	jne    0x14007ccf6
   14007ccd6:	48 8b 07             	mov    rax,QWORD PTR [rdi]
   14007ccd9:	48 8b cf             	mov    rcx,rdi
   14007ccdc:	ff 10                	call   QWORD PTR [rax]
   14007ccde:	b8 ff ff ff ff       	mov    eax,0xffffffff
   14007cce3:	f0 0f c1 47 0c       	lock xadd DWORD PTR [rdi+0xc],eax
   14007cce8:	83 f8 01             	cmp    eax,0x1
   14007cceb:	75 09                	jne    0x14007ccf6
   14007cced:	48 8b 07             	mov    rax,QWORD PTR [rdi]
   14007ccf0:	48 8b cf             	mov    rcx,rdi
   14007ccf3:	ff 50 08             	call   QWORD PTR [rax+0x8]
   14007ccf6:	49 83 c7 10          	add    r15,0x10
   14007ccfa:	4d 3b fc             	cmp    r15,r12
   14007ccfd:	48 8b 5c 24 20       	mov    rbx,QWORD PTR [rsp+0x20]
   14007cd02:	0f 85 f8 fd ff ff    	jne    0x14007cb00
   14007cd08:	4c 8b 74 24 40       	mov    r14,QWORD PTR [rsp+0x40]
   14007cd0d:	48 8b 74 24 38       	mov    rsi,QWORD PTR [rsp+0x38]
   14007cd12:	41 83 7d 24 0a       	cmp    DWORD PTR [r13+0x24],0xa
   14007cd17:	74 11                	je     0x14007cd2a
   14007cd19:	4d 8d 45 58          	lea    r8,[r13+0x58]
   14007cd1d:	0f b6 54 24 28       	movzx  edx,BYTE PTR [rsp+0x28]
   14007cd22:	48 8b cb             	mov    rcx,rbx
   14007cd25:	e8 96 e9 ff ff       	call   0x14007b6c0
   14007cd2a:	80 7c 24 28 00       	cmp    BYTE PTR [rsp+0x28],0x0
   14007cd2f:	74 27                	je     0x14007cd58
   14007cd31:	48 83 7c 24 58 00    	cmp    QWORD PTR [rsp+0x58],0x0
   14007cd37:	75 1f                	jne    0x14007cd58
   14007cd39:	49 8b 45 60          	mov    rax,QWORD PTR [r13+0x60]
   14007cd3d:	49 2b 45 58          	sub    rax,QWORD PTR [r13+0x58]
   14007cd41:	48 c1 f8 04          	sar    rax,0x4
   14007cd45:	48 85 c0             	test   rax,rax
   14007cd48:	74 0e                	je     0x14007cd58
   14007cd4a:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14007cd4e:	48 83 c1 10          	add    rcx,0x10
   14007cd52:	e8 69 bc fd ff       	call   0x1400589c0
   14007cd57:	90                   	nop
   14007cd58:	48 85 f6             	test   rsi,rsi
   14007cd5b:	74 2f                	je     0x14007cd8c
   14007cd5d:	b8 ff ff ff ff       	mov    eax,0xffffffff
   14007cd62:	f0 0f c1 46 08       	lock xadd DWORD PTR [rsi+0x8],eax
   14007cd67:	83 f8 01             	cmp    eax,0x1
   14007cd6a:	75 20                	jne    0x14007cd8c
   14007cd6c:	48 8b 06             	mov    rax,QWORD PTR [rsi]
   14007cd6f:	48 8b ce             	mov    rcx,rsi
   14007cd72:	ff 10                	call   QWORD PTR [rax]
   14007cd74:	b8 ff ff ff ff       	mov    eax,0xffffffff
   14007cd79:	f0 0f c1 46 0c       	lock xadd DWORD PTR [rsi+0xc],eax
   14007cd7e:	83 f8 01             	cmp    eax,0x1
   14007cd81:	75 09                	jne    0x14007cd8c
   14007cd83:	48 8b 06             	mov    rax,QWORD PTR [rsi]
   14007cd86:	48 8b ce             	mov    rcx,rsi
   14007cd89:	ff 50 08             	call   QWORD PTR [rax+0x8]
   14007cd8c:	49 83 c6 10          	add    r14,0x10
   14007cd90:	4c 89 74 24 40       	mov    QWORD PTR [rsp+0x40],r14
   14007cd95:	4c 3b 75 87          	cmp    r14,QWORD PTR [rbp-0x79]
   14007cd99:	48 8b 4c 24 50       	mov    rcx,QWORD PTR [rsp+0x50]
   14007cd9e:	bf 30 00 00 00       	mov    edi,0x30
   14007cda3:	0f 85 be e9 ff ff    	jne    0x14007b767
   14007cda9:	48 8b 4d df          	mov    rcx,QWORD PTR [rbp-0x21]
   14007cdad:	48 33 cc             	xor    rcx,rsp
   14007cdb0:	e8 fb f8 21 00       	call   0x14029c6b0
   14007cdb5:	4c 8d 9c 24 00 01 00 	lea    r11,[rsp+0x100]
   14007cdbc:	00 
   14007cdbd:	49 8b 5b 58          	mov    rbx,QWORD PTR [r11+0x58]
   14007cdc1:	41 0f 28 73 f0       	movaps xmm6,XMMWORD PTR [r11-0x10]
   14007cdc6:	41 0f 28 7b e0       	movaps xmm7,XMMWORD PTR [r11-0x20]
   14007cdcb:	45 0f 28 43 d0       	movaps xmm8,XMMWORD PTR [r11-0x30]
   14007cdd0:	45 0f 28 4b c0       	movaps xmm9,XMMWORD PTR [r11-0x40]
   14007cdd5:	49 8b e3             	mov    rsp,r11
   14007cdd8:	41 5f                	pop    r15
   14007cdda:	41 5e                	pop    r14
   14007cddc:	41 5d                	pop    r13
   14007cdde:	41 5c                	pop    r12
   14007cde0:	5f                   	pop    rdi
   14007cde1:	5e                   	pop    rsi
   14007cde2:	5d                   	pop    rbp
   14007cde3:	c3                   	ret
   14007cde4:	2c b9                	sub    al,0xb9
   14007cde6:	07                   	(bad)
   14007cde7:	00 06                	add    BYTE PTR [rsi],al
   14007cde9:	ba 07 00 5a bb       	mov    edx,0xbb5a0007
   14007cdee:	07                   	(bad)
   14007cdef:	00 70 bc             	add    BYTE PTR [rax-0x44],dh
   14007cdf2:	07                   	(bad)
   14007cdf3:	00 c4                	add    ah,al
   14007cdf5:	bc 07 00 18 be       	mov    esp,0xbe180007
   14007cdfa:	07                   	(bad)
   14007cdfb:	00 cb                	add    bl,cl
   14007cdfd:	c0 07 00             	rol    BYTE PTR [rdi],0x0
   14007ce00:	71 c2                	jno    0x14007cdc4
   14007ce02:	07                   	(bad)
   14007ce03:	00 e8                	add    al,ch
   14007ce05:	c4 07 00 cf          	(bad)
   14007ce09:	c8 07 00 c8          	enter  0x7,0xc8
   14007ce0d:	b8 07 00 f6 ba       	mov    eax,0xbaf60007
   14007ce12:	07                   	(bad)
   14007ce13:	00 ff                	add    bh,bh
   14007ce15:	ba 07 00 1a bb       	mov    edx,0xbb1a0007
   14007ce1a:	07                   	(bad)
   14007ce1b:	00 23                	add    BYTE PTR [rbx],ah
   14007ce1d:	bb 07 00 3e bb       	mov    ebx,0xbb3e0007
   14007ce22:	07                   	(bad)
   14007ce23:	00 3e                	add    BYTE PTR [rsi],bh
   14007ce25:	bb 07 00 3e bb       	mov    ebx,0xbb3e0007
   14007ce2a:	07                   	(bad)
   14007ce2b:	00 3e                	add    BYTE PTR [rsi],bh
   14007ce2d:	bb 07 00 08 bb       	mov    ebx,0xbb080007
   14007ce32:	07                   	(bad)
   14007ce33:	00 11                	add    BYTE PTR [rcx],dl
   14007ce35:	bb 07 00 2c bb       	mov    ebx,0xbb2c0007
   14007ce3a:	07                   	(bad)
   14007ce3b:	00                   	.byte 0
   14007ce3c:	35                   	.byte 0x35
   14007ce3d:	bb                   	.byte 0xbb
   14007ce3e:	07                   	(bad)
	...
