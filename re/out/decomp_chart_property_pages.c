=== FUN_140028da0 140028da0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140028da0(longlong param_1)

{
  int *piVar1;
  short sVar2;
  short sVar3;
  undefined8 *****pppppuVar4;
  undefined8 ****ppppuVar5;
  undefined8 *****pppppuVar6;
  bool bVar7;
  bool bVar8;
  int iVar9;
  HWND pHVar10;
  CWnd *pCVar11;
  longlong *plVar12;
  undefined8 *puVar13;
  longlong lVar14;
  short *psVar15;
  undefined8 *****pppppuVar16;
  undefined4 uVar17;
  wchar_t *pwVar18;
  undefined8 *puVar19;
  undefined8 ****ppppuVar20;
  undefined8 ****ppppuVar21;
  uint uVar22;
  uint uVar23;
  uint uVar24;
  longlong lVar25;
  undefined **ppuVar26;
  undefined8 uVar27;
  undefined1 auStack_108 [32];
  uint local_e8;
  uint local_e4;
  undefined8 *****local_e0;
  undefined8 ****ppppuStack_d8;
  undefined8 ****local_d0;
  undefined8 ****ppppuStack_c8;
  undefined8 ****local_c0;
  undefined8 uStack_b8;
  undefined8 ***local_b0;
  undefined8 ***pppuStack_a8;
  undefined8 *****local_a0;
  undefined8 ****ppppuStack_98;
  undefined8 ****local_90;
  undefined8 ****ppppuStack_88;
  undefined8 ****local_80;
  undefined8 *****local_78;
  undefined8 ****ppppuStack_70;
  undefined8 ****local_68;
  undefined8 ****ppppuStack_60;
  undefined8 *local_58;
  ulonglong local_50;
  
  local_50 = DAT_1403f19c0 ^ (ulonglong)auStack_108;
  local_e8 = 0;
  local_e4 = 0;
  pHVar10 = GetParent(*(HWND *)(param_1 + 0x40));
  pCVar11 = CWnd::FromHandle(pHVar10);
  plVar12 = (longlong *)FUN_140101490();
  if (plVar12 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  puVar13 = (undefined8 *)(**(code **)(*plVar12 + 0x18))(plVar12);
  local_58 = puVar13 + 3;
  ppppuStack_70 = (undefined8 ****)0x0;
  local_68 = (undefined8 ****)0x0;
  ppppuStack_60 = (undefined8 ****)0x7;
  local_78 = (undefined8 *****)0x0;
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x868) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    FUN_140003b50(&local_c0,&DAT_14034796c,0);
    pppppuVar16 = &local_c0;
    uVar24 = 0x80000;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  else {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_e0);
    pppppuVar16 = &local_e0;
    uVar24 = 0x100000;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar22 = uVar24 | 0x200000;
  local_e4 = uVar22;
  if (uVar24 >> 0x14 != 0) {
    uVar22 = uVar24 & 0xffefffff | 0x200000;
    local_e4 = uVar22;
    FUN_140002a40(&local_e0);
  }
  if ((uVar22 >> 0x13 & 1) != 0) {
    uVar22 = uVar22 & 0xfff7ffff;
    local_e4 = uVar22;
    FUN_140002a40(&local_c0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x100,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x870) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar22 = uVar22 | 0x400000;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar22 = uVar22 | 0x800000;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  if (uVar22 >> 0x17 != 0) {
    uVar22 = uVar22 & 0xff7fffff;
    FUN_140002a40(&local_c0);
  }
  if ((uVar22 & 0x400000) != 0) {
    uVar22 = uVar22 & 0xffbfffff;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x10,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x878) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar24 = 0x40000000;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar24 = 0x80000000;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  local_e4 = uVar22 | 0x1000001;
  local_e8 = uVar24;
  if ((int)uVar24 < 0) {
    uVar24 = uVar24 & 0x7fffffff;
    local_e8 = uVar24;
    FUN_140002a40(&local_c0);
  }
  if ((uVar24 >> 0x1e & 1) != 0) {
    uVar24 = uVar24 & 0xbfffffff;
    local_e8 = uVar24;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x30,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x880) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar22 = uVar22 | 0x3000001;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar22 = uVar22 | 0x5000001;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar23 = uVar22 | 0x8000000;
  local_e4 = uVar23;
  if (uVar22 >> 0x1a != 0) {
    uVar23 = uVar22 & 0xfbffffff | 0x8000000;
    local_e4 = uVar23;
    FUN_140002a40(&local_c0);
  }
  if ((uVar23 >> 0x19 & 1) != 0) {
    uVar23 = uVar23 & 0xfdffffff;
    local_e4 = uVar23;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x50,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x888) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar24 = uVar24 | 0x1000;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar24 = uVar24 | 0x2000;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar22 = uVar24 | 0x4000;
  local_e8 = uVar22;
  if ((uVar24 & 0x2000) != 0) {
    uVar22 = uVar24 & 0xffffdfff | 0x4000;
    local_e8 = uVar22;
    FUN_140002a40(&local_c0);
  }
  if ((uVar22 >> 0xc & 1) != 0) {
    uVar22 = uVar22 & 0xffffefff;
    local_e8 = uVar22;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x90,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x890) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar22 = uVar22 | 0x8000;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar22 = uVar22 | 0x10000;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar24 = uVar22 | 0x20000;
  local_e8 = uVar24;
  if ((uVar22 & 0x10000) != 0) {
    uVar24 = uVar22 & 0xfffeffff | 0x20000;
    local_e8 = uVar24;
    FUN_140002a40(&local_c0);
  }
  if ((uVar24 >> 0xf & 1) != 0) {
    uVar24 = uVar24 & 0xffff7fff;
    local_e8 = uVar24;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x70,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x8a0) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar24 = uVar24 | 0x40000;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar24 = uVar24 | 0x80000;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar22 = uVar24 | 0x100000;
  local_e8 = uVar22;
  if ((uVar24 & 0x80000) != 0) {
    uVar22 = uVar24 & 0xfff7ffff | 0x100000;
    local_e8 = uVar22;
    FUN_140002a40(&local_c0);
  }
  if ((uVar22 >> 0x12 & 1) != 0) {
    uVar22 = uVar22 & 0xfffbffff;
    local_e8 = uVar22;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0xb8,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x8a8) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar22 = uVar22 | 0x200000;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar22 = uVar22 | 0x400000;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar24 = uVar22 | 0x800000;
  local_e8 = uVar24;
  if ((uVar22 & 0x400000) != 0) {
    uVar24 = uVar22 & 0xffbfffff | 0x800000;
    local_e8 = uVar24;
    FUN_140002a40(&local_c0);
  }
  if ((uVar24 >> 0x15 & 1) != 0) {
    uVar24 = uVar24 & 0xffdfffff;
    local_e8 = uVar24;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0xd8,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x8b0) + 0x160))();
  *(undefined8 *)(*(longlong *)(pCVar11 + 0x7e60) + 0xf8) = *(undefined8 *)(lVar14 + 8);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x8e0) + 0x160))();
  *(undefined8 *)(*(longlong *)(pCVar11 + 0x7e60) + 0x230) = *(undefined8 *)(lVar14 + 8);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x8b8) + 0x160))();
  *(undefined4 *)(*(longlong *)(pCVar11 + 0x7e60) + 0x228) = *(undefined4 *)(lVar14 + 8);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x8c0) + 0x160))();
  *(bool *)(*(longlong *)(pCVar11 + 0x7e60) + 0x238) = *(short *)(lVar14 + 8) != 0;
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x8c8) + 0x160))();
  *(bool *)(*(longlong *)(pCVar11 + 0x7e60) + 0x239) = *(short *)(lVar14 + 8) != 0;
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x8d0) + 0x160))();
  *(bool *)(*(longlong *)(pCVar11 + 0x7e60) + 0x23a) = *(short *)(lVar14 + 8) != 0;
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x8d8) + 0x160))();
  *(bool *)(*(longlong *)(pCVar11 + 0x7e60) + 0x23b) = *(short *)(lVar14 + 8) != 0;
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x8e8) + 0x160))();
  *(bool *)(*(longlong *)(pCVar11 + 0x7e60) + 0xc) = *(short *)(lVar14 + 8) != 0;
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x8f0) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar24 = uVar24 | 0x1000000;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar24 = uVar24 | 0x2000000;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar22 = uVar24 | 0x4000000;
  local_e8 = uVar22;
  if ((uVar24 & 0x2000000) != 0) {
    uVar22 = uVar24 & 0xfdffffff | 0x4000000;
    local_e8 = uVar22;
    FUN_140002a40(&local_c0);
  }
  if ((uVar22 >> 0x18 & 1) != 0) {
    uVar22 = uVar22 & 0xfeffffff;
    local_e8 = uVar22;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x120,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x8f8) + 0x160))();
  *(undefined8 *)(*(longlong *)(pCVar11 + 0x7e60) + 0x140) = *(undefined8 *)(lVar14 + 8);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x900) + 0x160))();
  *(undefined8 *)(*(longlong *)(pCVar11 + 0x7e60) + 0x148) = *(undefined8 *)(lVar14 + 8);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x908) + 0x160))();
  *(undefined8 *)(*(longlong *)(pCVar11 + 0x7e60) + 0x150) = *(undefined8 *)(lVar14 + 8);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x910) + 0x160))();
  *(bool *)(*(longlong *)(pCVar11 + 0x7e60) + 0x23c) = *(double *)(lVar14 + 8) != 0.0;
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x918) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar22 = uVar22 | 0x8000000;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar22 = uVar22 | 0x10000000;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar24 = uVar22 | 0x20000000;
  local_e8 = uVar24;
  if ((uVar22 & 0x10000000) != 0) {
    uVar24 = uVar22 & 0xefffffff | 0x20000000;
    local_e8 = uVar24;
    FUN_140002a40(&local_c0);
  }
  if ((uVar24 >> 0x1b & 1) != 0) {
    uVar24 = uVar24 & 0xf7ffffff;
    local_e8 = uVar24;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x158,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x920) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar23 = uVar23 | 2;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar23 = uVar23 | 4;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar22 = uVar23 | 8;
  local_e4 = uVar22;
  if ((uVar23 & 4) != 0) {
    uVar22 = uVar23 & 0xfffffffb | 8;
    local_e4 = uVar22;
    FUN_140002a40(&local_c0);
  }
  if ((uVar22 & 2) != 0) {
    uVar22 = uVar22 & 0xfffffffd;
    local_e4 = uVar22;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x178,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x928) + 0x160))();
  *(bool *)(*(longlong *)(pCVar11 + 0x7e60) + 0x1b8) = *(short *)(lVar14 + 8) != 0;
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x930) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar22 = uVar22 | 0x10;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar22 = uVar22 | 0x20;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar23 = uVar22 | 0x40;
  local_e4 = uVar23;
  if ((uVar22 & 0x20) != 0) {
    uVar23 = uVar22 & 0xffffffdf | 0x40;
    local_e4 = uVar23;
    FUN_140002a40(&local_c0);
  }
  if ((uVar23 & 0x10) != 0) {
    uVar23 = uVar23 & 0xffffffef;
    local_e4 = uVar23;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x198,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x938) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar23 = uVar23 | 0x80;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar23 = uVar23 | 0x100;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar22 = uVar23 | 0x200;
  local_e4 = uVar22;
  if ((uVar23 & 0x100) != 0) {
    uVar22 = uVar23 & 0xfffffeff | 0x200;
    local_e4 = uVar22;
    FUN_140002a40(&local_c0);
  }
  if ((char)uVar22 < '\0') {
    uVar22 = uVar22 & 0xffffff7f;
    local_e4 = uVar22;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x1e8,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x940) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar22 = uVar22 | 0x400;
    ppppuVar20 = &local_d0;
    ppppuVar21 = &ppppuStack_c8;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar22 = uVar22 | 0x800;
    ppppuVar20 = &local_b0;
    ppppuVar21 = &pppuStack_a8;
  }
  local_a0 = (undefined8 *****)*pppppuVar16;
  ppppuStack_98 = pppppuVar16[1];
  local_90 = pppppuVar16[2];
  ppppuStack_88 = pppppuVar16[3];
  *ppppuVar20 = (undefined8 ***)0x0;
  *ppppuVar21 = (undefined8 ***)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar23 = uVar22 | 0x1000;
  local_e4 = uVar23;
  if ((uVar22 & 0x800) != 0) {
    uVar23 = uVar22 & 0xfffff7ff | 0x1000;
    local_e4 = uVar23;
    FUN_140002a40(&local_c0);
  }
  if ((uVar23 >> 10 & 1) != 0) {
    uVar23 = uVar23 & 0xfffffbff;
    local_e4 = uVar23;
    FUN_140002a40(&local_e0);
  }
  FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x208,&local_a0);
  FUN_140002a40(&local_a0);
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x898) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_e0 = (undefined8 *****)0x0;
    ppppuStack_d8 = (undefined8 ****)0x0;
    local_d0 = (undefined8 ****)0x0;
    ppppuStack_c8 = (undefined8 ****)0x0;
    FUN_140003b50(&local_e0,&DAT_14034796c,0);
    pppppuVar16 = &local_e0;
    uVar23 = uVar23 | 0x2000;
  }
  else {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    FUN_140003b50(&local_c0);
    pppppuVar16 = &local_c0;
    uVar23 = uVar23 | 0x4000;
  }
  pppppuVar4 = (undefined8 *****)*pppppuVar16;
  ppppuVar20 = pppppuVar16[1];
  local_a0 = pppppuVar4;
  ppppuStack_98 = ppppuVar20;
  ppppuVar21 = pppppuVar16[2];
  ppppuVar5 = pppppuVar16[3];
  pppppuVar16[2] = (undefined8 ****)0x0;
  local_90 = ppppuVar21;
  pppppuVar16[3] = (undefined8 ****)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  uVar22 = uVar23 | 0x8000;
  local_e4 = uVar22;
  ppppuStack_88 = ppppuVar5;
  if ((uVar23 & 0x4000) != 0) {
    uVar22 = uVar23 & 0xffffbfff | 0x8000;
    local_e4 = uVar22;
    FUN_140002a40(&local_c0);
  }
  if ((uVar22 >> 0xd & 1) != 0) {
    local_e4 = uVar22 & 0xffffdfff;
    FUN_140002a40(&local_e0);
  }
  local_90 = (undefined8 ****)0x0;
  ppppuStack_88 = (undefined8 ****)0x7;
  local_a0 = (undefined8 *****)((ulonglong)local_a0 & 0xffffffffffff0000);
  local_78 = pppppuVar4;
  ppppuStack_70 = ppppuVar20;
  local_68 = ppppuVar21;
  ppppuStack_60 = ppppuVar5;
  FUN_140002a40();
  lVar14 = *(longlong *)(pCVar11 + 0x7e60);
  if (*(char *)(lVar14 + 0xc) == '\0') {
    local_80 = ppppuVar5;
    pppppuVar16 = &local_78;
    if ((undefined8 ****)0x7 < ppppuVar5) {
      pppppuVar16 = pppppuVar4;
    }
    if (ppppuVar21 == (undefined8 ****)0x5) {
      pwVar18 = L"BASIC";
      lVar25 = 5;
      do {
        if (*(wchar_t *)((longlong)(pppppuVar16 + -0x28069291) + (longlong)pwVar18) != *pwVar18)
        goto LAB_140029f42;
        pwVar18 = pwVar18 + 1;
        lVar25 = lVar25 + -1;
      } while (lVar25 != 0);
      *(undefined4 *)(lVar14 + 0xb0) = 0;
    }
    else {
LAB_140029f42:
      pppppuVar16 = &local_78;
      if ((undefined8 ****)0x7 < ppppuVar5) {
        pppppuVar16 = pppppuVar4;
      }
      if (ppppuVar21 == (undefined8 ****)0x8) {
        pwVar18 = L"ADVANCED";
        lVar25 = 8;
        do {
          if (*(wchar_t *)((longlong)(pppppuVar16 + -0x28069293) + (longlong)pwVar18) != *pwVar18)
          goto LAB_140029f8a;
          pwVar18 = pwVar18 + 1;
          lVar25 = lVar25 + -1;
        } while (lVar25 != 0);
        *(undefined4 *)(lVar14 + 0xb0) = 1;
      }
      else {
LAB_140029f8a:
        pppppuVar16 = &local_78;
        if ((undefined8 ****)0x7 < ppppuVar5) {
          pppppuVar16 = pppppuVar4;
        }
        if (ppppuVar21 == (undefined8 ****)0x6) {
          pwVar18 = L"EXPERT";
          lVar25 = 6;
          do {
            if (*(wchar_t *)((longlong)(pppppuVar16 + -0x28069296) + (longlong)pwVar18) != *pwVar18)
            goto LAB_140029fd4;
            pwVar18 = pwVar18 + 1;
            lVar25 = lVar25 + -1;
          } while (lVar25 != 0);
          *(undefined4 *)(lVar14 + 0xb0) = 2;
        }
        else {
LAB_140029fd4:
          pppppuVar16 = &local_78;
          if ((undefined8 ****)0x7 < ppppuVar5) {
            pppppuVar16 = pppppuVar4;
          }
          if (ppppuVar21 == (undefined8 ****)0x6) {
            pwVar18 = L"MASTER";
            lVar25 = 6;
            do {
              if (*(wchar_t *)((longlong)(pppppuVar16 + -0x28069298) + (longlong)pwVar18) !=
                  *pwVar18) goto LAB_14002a024;
              pwVar18 = pwVar18 + 1;
              lVar25 = lVar25 + -1;
            } while (lVar25 != 0);
            *(undefined4 *)(lVar14 + 0xb0) = 3;
          }
          else {
LAB_14002a024:
            pppppuVar16 = &local_78;
            if ((undefined8 ****)0x7 < ppppuVar5) {
              pppppuVar16 = pppppuVar4;
            }
            if (ppppuVar21 == (undefined8 ****)0xb) {
              pwVar18 = L"WORLD\'S END";
              lVar25 = 0xb;
              do {
                if (*(wchar_t *)((longlong)(pppppuVar16 + -0x2806929a) + (longlong)pwVar18) !=
                    *pwVar18) goto LAB_14002a069;
                pwVar18 = pwVar18 + 1;
                lVar25 = lVar25 + -1;
              } while (lVar25 != 0);
              *(undefined4 *)(lVar14 + 0xb0) = 4;
            }
            else {
LAB_14002a069:
              *(undefined4 *)(lVar14 + 0xb0) = 5;
            }
          }
        }
      }
    }
  }
  else {
    local_80 = ppppuVar5;
    pppppuVar16 = &local_78;
    if ((undefined8 ****)0x7 < ppppuVar5) {
      pppppuVar16 = pppppuVar4;
    }
    if (ppppuVar21 == (undefined8 ****)0xb) {
      pwVar18 = L"WORLD\'S END";
      lVar25 = 0xb;
      do {
        if (*(wchar_t *)((longlong)(pppppuVar16 + -0x2806929a) + (longlong)pwVar18) != *pwVar18)
        goto LAB_14002a0be;
        pwVar18 = pwVar18 + 1;
        lVar25 = lVar25 + -1;
      } while (lVar25 != 0);
      uVar17 = 4;
    }
    else {
LAB_14002a0be:
      uVar17 = 5;
    }
    *(undefined4 *)(lVar14 + 0xb0) = uVar17;
    lVar14 = *(longlong *)(pCVar11 + 0x7e60);
    if (*(int *)(lVar14 + 0xb0) == 5) {
      puVar19 = (undefined8 *)(lVar14 + 0xb8);
      if (7 < *(ulonglong *)(lVar14 + 0xd0)) {
        puVar19 = (undefined8 *)*puVar19;
      }
      iVar9 = FUN_1402a8f4c(puVar19,0,10);
      if (iVar9 < 0x10) {
        FUN_14000cf80(*(longlong *)(pCVar11 + 0x7e60) + 0xb8,&DAT_140347ea0,2);
      }
    }
  }
  lVar14 = (**(code **)(**(longlong **)(param_1 + 0x948) + 0x160))();
  if (*(longlong *)(lVar14 + 8) == 0) {
    local_c0 = (undefined8 ****)0x0;
    uStack_b8 = 0;
    local_b0 = (undefined8 ***)0x0;
    pppuStack_a8 = (undefined8 ***)0x0;
    uVar27 = FUN_140003b50(&local_c0,&DAT_14034796c,0);
    pppppuVar16 = &local_c0;
    bVar8 = true;
    bVar7 = false;
  }
  else {
    local_a0 = (undefined8 *****)0x0;
    ppppuStack_98 = (undefined8 ****)0x0;
    local_90 = (undefined8 ****)0x0;
    ppppuStack_88 = (undefined8 ****)0x0;
    lVar25 = -1;
    do {
      lVar25 = lVar25 + 1;
    } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
    uVar27 = FUN_140003b50();
    pppppuVar16 = &local_a0;
    bVar8 = false;
    bVar7 = true;
  }
  pppppuVar6 = (undefined8 *****)*pppppuVar16;
  ppppuVar20 = pppppuVar16[1];
  local_e0 = pppppuVar6;
  ppppuStack_d8 = ppppuVar20;
  ppppuVar21 = pppppuVar16[2];
  ppppuVar5 = pppppuVar16[3];
  pppppuVar16[2] = (undefined8 ****)0x0;
  pppppuVar16[3] = (undefined8 ****)0x7;
  *(undefined2 *)pppppuVar16 = 0;
  local_d0 = ppppuVar21;
  ppppuStack_c8 = ppppuVar5;
  if (bVar7) {
    uVar27 = FUN_140002a40(&local_a0);
  }
  if (bVar8) {
    uVar27 = FUN_140002a40(&local_c0);
  }
  if ((undefined8 ****)0x7 < local_80) {
    pppppuVar16 = pppppuVar4;
    if (0xfff < (longlong)local_80 * 2 + 2U) {
      pppppuVar16 = (undefined8 *****)pppppuVar4[-1];
      if (0x1f < (ulonglong)((longlong)pppppuVar4 + (-8 - (longlong)pppppuVar16))) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(uVar27,(longlong)local_80 * 2 + 0x29);
      }
    }
    FUN_140004c40(pppppuVar16);
  }
  local_d0 = (undefined8 ****)0x0;
  ppppuStack_c8 = (undefined8 ****)0x7;
  local_e0 = (undefined8 *****)((ulonglong)local_e0 & 0xffffffffffff0000);
  local_78 = pppppuVar6;
  ppppuStack_70 = ppppuVar20;
  local_68 = ppppuVar21;
  ppppuStack_60 = ppppuVar5;
  FUN_140002a40(&local_e0);
  ppuVar26 = &PTR_u_Auto_1403f2640;
  psVar15 = (short *)PTR_u_Auto_1403f2640;
  do {
    if (psVar15 == (short *)0x0) {
LAB_14002a2ae:
      lVar14 = (**(code **)(**(longlong **)(param_1 + 0x950) + 0x160))();
      if (*(longlong *)(lVar14 + 8) == 0) {
        local_e0 = (undefined8 *****)0x0;
        ppppuStack_d8 = (undefined8 ****)0x0;
        local_d0 = (undefined8 ****)0x0;
        ppppuStack_c8 = (undefined8 ****)0x0;
        FUN_140003b50(&local_e0,&DAT_14034796c,0);
        pppppuVar16 = &local_e0;
        uVar24 = uVar24 | 8;
        ppppuVar20 = &local_d0;
        ppppuVar21 = &ppppuStack_c8;
      }
      else {
        local_c0 = (undefined8 ****)0x0;
        uStack_b8 = 0;
        local_b0 = (undefined8 ***)0x0;
        pppuStack_a8 = (undefined8 ***)0x0;
        lVar25 = -1;
        do {
          lVar25 = lVar25 + 1;
        } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
        FUN_140003b50(&local_c0);
        pppppuVar16 = &local_c0;
        uVar24 = uVar24 | 0x10;
        ppppuVar20 = &local_b0;
        ppppuVar21 = &pppuStack_a8;
      }
      local_a0 = (undefined8 *****)*pppppuVar16;
      ppppuStack_98 = pppppuVar16[1];
      local_90 = pppppuVar16[2];
      ppppuStack_88 = pppppuVar16[3];
      *ppppuVar20 = (undefined8 ***)0x0;
      *ppppuVar21 = (undefined8 ***)0x7;
      *(undefined2 *)pppppuVar16 = 0;
      uVar22 = uVar24 | 0x20;
      local_e8 = uVar22;
      if ((uVar24 & 0x10) != 0) {
        uVar22 = uVar24 & 0xffffffef | 0x20;
        local_e8 = uVar22;
        FUN_140002a40(&local_c0);
      }
      if ((uVar22 & 8) != 0) {
        uVar22 = uVar22 & 0xfffffff7;
        local_e8 = uVar22;
        FUN_140002a40(&local_e0);
      }
      FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x280,&local_a0);
      FUN_140002a40(&local_a0);
      lVar14 = (**(code **)(**(longlong **)(param_1 + 0x958) + 0x160))();
      if (*(longlong *)(lVar14 + 8) == 0) {
        local_e0 = (undefined8 *****)0x0;
        ppppuStack_d8 = (undefined8 ****)0x0;
        local_d0 = (undefined8 ****)0x0;
        ppppuStack_c8 = (undefined8 ****)0x0;
        FUN_140003b50(&local_e0,&DAT_14034796c,0);
        pppppuVar16 = &local_e0;
        uVar22 = uVar22 | 1;
        ppppuVar20 = &local_d0;
        ppppuVar21 = &ppppuStack_c8;
      }
      else {
        local_c0 = (undefined8 ****)0x0;
        uStack_b8 = 0;
        local_b0 = (undefined8 ***)0x0;
        pppuStack_a8 = (undefined8 ***)0x0;
        lVar25 = -1;
        do {
          lVar25 = lVar25 + 1;
        } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
        FUN_140003b50(&local_c0);
        pppppuVar16 = &local_c0;
        uVar22 = uVar22 | 2;
        ppppuVar20 = &local_b0;
        ppppuVar21 = &pppuStack_a8;
      }
      local_a0 = (undefined8 *****)*pppppuVar16;
      ppppuStack_98 = pppppuVar16[1];
      local_90 = pppppuVar16[2];
      ppppuStack_88 = pppppuVar16[3];
      *ppppuVar20 = (undefined8 ***)0x0;
      *ppppuVar21 = (undefined8 ***)0x7;
      *(undefined2 *)pppppuVar16 = 0;
      uVar24 = uVar22 | 4;
      local_e8 = uVar24;
      if ((uVar22 & 2) != 0) {
        uVar24 = uVar22 & 0xfffffffd | 4;
        local_e8 = uVar24;
        FUN_140002a40(&local_c0);
      }
      if ((uVar24 & 1) != 0) {
        uVar24 = uVar24 & 0xfffffffe;
        local_e8 = uVar24;
        FUN_140002a40(&local_e0);
      }
      FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x2a0,&local_a0);
      FUN_140002a40(&local_a0);
      lVar14 = (**(code **)(**(longlong **)(param_1 + 0x960) + 0x160))();
      if (*(longlong *)(lVar14 + 8) == 0) {
        local_e0 = (undefined8 *****)0x0;
        ppppuStack_d8 = (undefined8 ****)0x0;
        local_d0 = (undefined8 ****)0x0;
        ppppuStack_c8 = (undefined8 ****)0x0;
        FUN_140003b50(&local_e0,&DAT_14034796c,0);
        pppppuVar16 = &local_e0;
        uVar24 = uVar24 | 0x40;
        ppppuVar20 = &local_d0;
        ppppuVar21 = &ppppuStack_c8;
      }
      else {
        local_c0 = (undefined8 ****)0x0;
        uStack_b8 = 0;
        local_b0 = (undefined8 ***)0x0;
        pppuStack_a8 = (undefined8 ***)0x0;
        lVar25 = -1;
        do {
          lVar25 = lVar25 + 1;
        } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
        FUN_140003b50(&local_c0);
        pppppuVar16 = &local_c0;
        uVar24 = uVar24 | 0x80;
        ppppuVar20 = &local_b0;
        ppppuVar21 = &pppuStack_a8;
      }
      local_a0 = (undefined8 *****)*pppppuVar16;
      ppppuStack_98 = pppppuVar16[1];
      local_90 = pppppuVar16[2];
      ppppuStack_88 = pppppuVar16[3];
      *ppppuVar20 = (undefined8 ***)0x0;
      *ppppuVar21 = (undefined8 ***)0x7;
      *(undefined2 *)pppppuVar16 = 0;
      uVar22 = uVar24 | 0x100;
      local_e8 = uVar22;
      if ((char)uVar24 < '\0') {
        uVar22 = uVar24 & 0xffffff7f | 0x100;
        local_e8 = uVar22;
        FUN_140002a40(&local_c0);
      }
      if ((uVar22 & 0x40) != 0) {
        local_e8 = uVar22 & 0xffffffbf;
        FUN_140002a40(&local_e0);
      }
      FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x2c0,&local_a0);
      FUN_140002a40(&local_a0);
      lVar14 = (**(code **)(**(longlong **)(param_1 + 0x968) + 0x160))();
      if (*(longlong *)(lVar14 + 8) == 0) {
        local_e0 = (undefined8 *****)0x0;
        ppppuStack_d8 = (undefined8 ****)0x0;
        local_d0 = (undefined8 ****)0x0;
        ppppuStack_c8 = (undefined8 ****)0x0;
        FUN_140003b50(&local_e0,&DAT_14034796c,0);
        pppppuVar16 = &local_e0;
        bVar8 = true;
        bVar7 = false;
        ppppuVar20 = &local_d0;
        ppppuVar21 = &ppppuStack_c8;
      }
      else {
        local_c0 = (undefined8 ****)0x0;
        uStack_b8 = 0;
        local_b0 = (undefined8 ***)0x0;
        pppuStack_a8 = (undefined8 ***)0x0;
        lVar25 = -1;
        do {
          lVar25 = lVar25 + 1;
        } while (*(short *)(*(longlong *)(lVar14 + 8) + lVar25 * 2) != 0);
        FUN_140003b50(&local_c0);
        pppppuVar16 = &local_c0;
        bVar8 = false;
        bVar7 = true;
        ppppuVar20 = &local_b0;
        ppppuVar21 = &pppuStack_a8;
      }
      local_a0 = (undefined8 *****)*pppppuVar16;
      ppppuStack_98 = pppppuVar16[1];
      local_90 = pppppuVar16[2];
      ppppuStack_88 = pppppuVar16[3];
      *ppppuVar20 = (undefined8 ***)0x0;
      *ppppuVar21 = (undefined8 ***)0x7;
      *(undefined2 *)pppppuVar16 = 0;
      if (bVar7) {
        FUN_140002a40(&local_c0);
      }
      if (bVar8) {
        FUN_140002a40(&local_e0);
      }
      FUN_140003010(*(longlong *)(pCVar11 + 0x7e60) + 0x2e0,&local_a0);
      FUN_140002a40(&local_a0);
      lVar14 = (**(code **)(**(longlong **)(param_1 + 0x970) + 0x160))();
      *(undefined4 *)(*(longlong *)(pCVar11 + 0x7e60) + 4) = *(undefined4 *)(lVar14 + 8);
      _guard_check_icall(param_1);
      FUN_140002a40(&local_78);
      LOCK();
      piVar1 = (int *)(puVar13 + 2);
      iVar9 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar9 < 2) {
        (**(code **)(*(longlong *)*puVar13 + 8))();
      }
      return;
    }
    pppppuVar16 = &local_78;
    if ((undefined8 ****)0x7 < ppppuStack_60) {
      pppppuVar16 = local_78;
    }
    lVar14 = (longlong)pppppuVar16 - (longlong)psVar15;
    do {
      sVar2 = *psVar15;
      sVar3 = *(short *)((longlong)psVar15 + lVar14);
      if (sVar2 != sVar3) break;
      psVar15 = psVar15 + 1;
    } while (sVar3 != 0);
    if (sVar2 == sVar3) {
      *(int *)(*(longlong *)(pCVar11 + 0x7e60) + 0x1e0) =
           (int)((longlong)(ppuVar26 + -0x2807e4c8) >> 3) + -1;
      goto LAB_14002a2ae;
    }
    ppuVar26 = ppuVar26 + 1;
    psVar15 = (short *)*ppuVar26;
  } while( true );
}


=== FUN_14002aef0 14002aef0

undefined8 FUN_14002aef0(longlong param_1)

{
  HWND pHVar1;
  CWnd *pCVar2;
  undefined8 *puVar3;
  
  FUN_140092700();
  pHVar1 = GetParent(*(HWND *)(param_1 + 0x40));
  pCVar2 = CWnd::FromHandle(pHVar1);
  puVar3 = (undefined8 *)(*(longlong *)(pCVar2 + 0x7e60) + 0x300);
  if (7 < *(ulonglong *)(*(longlong *)(pCVar2 + 0x7e60) + 0x318)) {
    puVar3 = (undefined8 *)*puVar3;
  }
  FUN_1400fee54(param_1 + 0x1a0,puVar3);
  return 1;
}


=== FUN_14002af40 14002af40

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14002af40(longlong param_1)

{
  int *piVar1;
  int iVar2;
  HWND pHVar3;
  CWnd *pCVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined1 auStack_38 [32];
  longlong local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_38;
  pHVar3 = GetParent(*(HWND *)(param_1 + 0x40));
  pCVar4 = CWnd::FromHandle(pHVar3);
  local_18 = 0;
  plVar5 = (longlong *)FUN_140101490();
  if (plVar5 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_18 = (**(code **)(*plVar5 + 0x18))(plVar5);
  local_18 = local_18 + 0x18;
  FUN_1400f634c(param_1 + 0x1a0,&local_18);
  lVar6 = -1;
  do {
    lVar6 = lVar6 + 1;
  } while (*(short *)(local_18 + lVar6 * 2) != 0);
  FUN_14000cf80(*(longlong *)(pCVar4 + 0x7e60) + 0x300);
  _guard_check_icall(param_1);
  LOCK();
  piVar1 = (int *)(local_18 + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_18 + -0x18) + 8))();
  }
  return;
}


=== thunk_FUN_1400924e0 14002b450

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined4 thunk_FUN_1400924e0(longlong param_1)

{
  undefined4 uVar1;
  undefined1 auStack_38 [32];
  undefined4 auStack_18 [2];
  ulonglong uStack_10;
  
  uStack_10 = DAT_1403f19c0 ^ (ulonglong)auStack_38;
  uVar1 = FUN_140127e44();
  if (*(char *)(param_1 + 0x7230) != '\0') {
    auStack_18[0] = 1;
    FUN_14012f138(*(undefined8 *)(param_1 + 0x40),0x14,auStack_18,4);
    auStack_18[0] = 0x1f1f1f;
    FUN_14012f138(*(undefined8 *)(param_1 + 0x40),0x23,auStack_18,4);
    EnumChildWindows(*(HWND *)(param_1 + 0x40),(WNDENUMPROC)&LAB_140092e40,param_1);
  }
  FUN_14008f360(*(undefined8 *)(param_1 + 0x7250));
  return uVar1;
}


=== FUN_140023d90 140023d90

void FUN_140023d90(longlong param_1,undefined8 param_2)

{
  FUN_140102178(param_2,0x3ef,param_1 + 0x1b0);
  return;
}


=== FUN_1400925b0 1400925b0

undefined8
FUN_1400925b0(longlong param_1,int param_2,undefined8 param_3,undefined8 param_4,undefined8 param_5)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  char cVar6;
  undefined8 uVar7;
  longlong *local_48;
  longlong *local_40;
  
  if ((param_2 == 0x81) && (*(longlong *)(param_1 + 0x7250) == 0)) {
    local_40 = (longlong *)FUN_1400f3188(0x70);
    if (local_40 == (longlong *)0x0) {
      local_40 = (longlong *)0x0;
    }
    else {
      *local_40 = 0;
      local_40[1] = 0;
      *(undefined4 *)(local_40 + 1) = 1;
      *(undefined4 *)((longlong)local_40 + 0xc) = 1;
      *local_40 = (longlong)std::_Ref_count_obj2<CMargreteCustomWndFrame>::vftable;
      local_48 = local_40;
      FUN_14008f020(local_40 + 2,param_1);
    }
    local_48 = local_40 + 2;
    FUN_140004910(param_1 + 0x7250,&local_48);
    plVar5 = local_40;
    if (local_40 != (longlong *)0x0) {
      LOCK();
      plVar1 = local_40 + 1;
      lVar4 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*local_40)(local_40);
        LOCK();
        piVar2 = (int *)((longlong)plVar5 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar5 + 8))(plVar5);
        }
      }
    }
  }
  if (*(longlong *)(param_1 + 0x7250) != 0) {
    cVar6 = FUN_14008f470(*(longlong *)(param_1 + 0x7250),*(undefined8 *)(param_1 + 0x40),param_2,
                          param_3,param_4,param_5);
    if (cVar6 != '\0') {
      return 1;
    }
  }
  uVar7 = FUN_1400f7cd8(param_1,param_2,param_3,param_4);
  return uVar7;
}


=== FUN_1400924d0 1400924d0

undefined ** FUN_1400924d0(void)

{
  return &PTR_FUN_14038ba70;
}


=== FUN_1400926f0 1400926f0

undefined ** FUN_1400926f0(void)

{
  return &PTR_FUN_14038ba20;
}


