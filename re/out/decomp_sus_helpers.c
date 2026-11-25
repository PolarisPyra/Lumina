=== FUN_140069be0 140069be0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_140069be0(undefined8 *param_1,undefined8 *param_2)

{
  undefined8 *puVar1;
  longlong *plVar2;
  longlong lVar3;
  undefined8 *puVar4;
  undefined1 auStack_68 [32];
  undefined8 *local_48;
  longlong *local_38;
  undefined8 *local_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  *param_1 = ChuniChartSusParser::vftable;
  puVar1 = param_1 + 1;
  *puVar1 = 0;
  param_1[2] = 0;
  param_1[3] = 0;
  param_1[4] = 7;
  *(undefined2 *)puVar1 = 0;
  param_1[5] = 0;
  param_1[6] = 0;
  param_1[7] = 0;
  param_1[8] = 0;
  param_1[9] = 0;
  plVar2 = param_1 + 10;
  *plVar2 = 0;
  param_1[0xb] = 0;
  local_48 = param_1;
  local_38 = plVar2;
  local_30 = param_2;
  lVar3 = FUN_1400f3188(0x30);
  *(longlong *)lVar3 = lVar3;
  *(longlong *)(lVar3 + 8) = lVar3;
  *(longlong *)(lVar3 + 0x10) = lVar3;
  *(undefined2 *)(lVar3 + 0x18) = 0x101;
  *plVar2 = lVar3;
  param_1[0xc] = 0;
  param_1[0xd] = 0;
  param_1[0xe] = 0;
  param_1[0xf] = 0;
  param_1[0x10] = 0;
  param_1[0x11] = 0;
  param_1[0x12] = 0;
  if (puVar1 != param_2) {
    puVar4 = param_2;
    if (7 < (ulonglong)param_2[3]) {
      puVar4 = (undefined8 *)*param_2;
    }
    FUN_14000cf80(puVar1,puVar4,param_2[2]);
  }
  FUN_140002a40(param_2);
  return param_1;
}


=== FUN_14007d4d0 14007d4d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_14007d4d0(undefined8 *param_1,undefined8 *param_2)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  undefined1 auStack_48 [32];
  undefined8 *local_28;
  undefined8 *local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  *param_1 = ChuniChartUgcParser::vftable;
  puVar1 = param_1 + 1;
  *puVar1 = 0;
  param_1[2] = 0;
  param_1[3] = 0;
  param_1[4] = 7;
  *(undefined2 *)puVar1 = 0;
  param_1[5] = 0;
  param_1[6] = 0;
  param_1[7] = 0;
  param_1[8] = 0;
  param_1[9] = 0;
  param_1[10] = 0;
  param_1[0xb] = 0;
  param_1[0xc] = 0;
  param_1[0xd] = 0;
  param_1[0xe] = 0;
  param_1[0xf] = 0;
  param_1[0x10] = 0;
  param_1[0x11] = 0;
  param_1[0x12] = 0;
  param_1[0x13] = 0;
  *(undefined4 *)(param_1 + 0x14) = 0;
  *(undefined1 *)((longlong)param_1 + 0xa4) = 0;
  param_1[0x15] = 0x3ff0000000000000;
  param_1[0x16] = 0;
  param_1[0x17] = 0;
  param_1[0x18] = 0;
  *(undefined1 *)(param_1 + 0x19) = 0;
  local_28 = param_1;
  local_18 = param_2;
  if (puVar1 != param_2) {
    puVar2 = param_2;
    if (7 < (ulonglong)param_2[3]) {
      puVar2 = (undefined8 *)*param_2;
    }
    FUN_14000cf80(puVar1,puVar2,param_2[2]);
  }
  FUN_140002a40(param_2);
  return param_1;
}


=== FUN_14006ea40 14006ea40

undefined8 * FUN_14006ea40(undefined8 *param_1)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 *puVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  longlong *plVar8;
  undefined8 *puVar9;
  
  *param_1 = 0;
  param_1[1] = 0;
  puVar5 = (undefined8 *)FUN_1400f3188(200);
  if (puVar5 == (undefined8 *)0x0) {
    puVar6 = (undefined8 *)0x10;
    param_1[1] = 0;
    *param_1 = 0x10;
    puVar9 = (undefined8 *)0x10;
  }
  else {
    *puVar5 = 0;
    puVar5[1] = 0;
    *(undefined4 *)(puVar5 + 1) = 1;
    *(undefined4 *)((longlong)puVar5 + 0xc) = 1;
    *puVar5 = std::
              _Ref_count_obj2<`public:_static_class_std::shared_ptr<ChuniChartSusParser::SusRawNote>___cdecl_ChuniChartObject::create<ChuniChartSusParser::SusRawNote>(void)'::`2'::DummyClass>
              ::vftable;
    FUN_1402d2e00(puVar5 + 2,0,0xb8);
    *(undefined4 *)(puVar5 + 3) = 0;
    puVar5[2] = `public:_static_class_std::shared_ptr<ChuniChartSusParser::SusRawNote>___cdecl_ChuniChartObject::create<ChuniChartSusParser::SusRawNote>(void)'
                ::__l2::DummyClass::vftable;
    puVar6 = puVar5 + 2;
    puVar5[4] = 0;
    puVar5[5] = 0;
    puVar5[6] = 0;
    puVar5[7] = 0;
    puVar5[8] = 0;
    *(undefined4 *)(puVar5 + 9) = 0;
    *(undefined4 *)((longlong)puVar5 + 0x4c) = 1;
    puVar5[10] = 0x50;
    puVar5[0xb] = 0;
    *(undefined4 *)(puVar5 + 0xc) = 0;
    puVar5[0xd] = 0;
    puVar5[0xe] = 0;
    puVar5[0xf] = 0;
    puVar5[0x10] = 0;
    puVar5[0x11] = 0;
    puVar5[0x12] = 0;
    puVar5[0x13] = 0;
    puVar5[0x14] = 1;
    *(undefined4 *)(puVar5 + 0x15) = 0;
    puVar5[0x16] = 0;
    puVar5[0x17] = 0;
    puVar5[0x18] = 0;
    *param_1 = puVar6;
    param_1[1] = puVar5;
    if (puVar6 == (undefined8 *)0x0) {
      plVar8 = (longlong *)0x0;
      puVar9 = (undefined8 *)0x0;
      goto LAB_14006eb85;
    }
    puVar9 = puVar6;
    if (puVar5 != (undefined8 *)0x0) {
      LOCK();
      *(int *)(puVar5 + 1) = *(int *)(puVar5 + 1) + 1;
      UNLOCK();
      puVar6 = (undefined8 *)*param_1;
    }
  }
  plVar8 = (longlong *)param_1[1];
LAB_14006eb85:
  plVar7 = (longlong *)0x0;
  puVar5 = (undefined8 *)0x0;
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    *(int *)((longlong)plVar8 + 0xc) = *(int *)((longlong)plVar8 + 0xc) + 1;
    UNLOCK();
    plVar7 = plVar8;
    puVar5 = puVar9;
  }
  plVar3 = (longlong *)puVar6[3];
  puVar6[2] = puVar5;
  puVar6[3] = plVar7;
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar3 + 0xc);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 == 1) {
      (**(code **)(*plVar3 + 8))();
    }
  }
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    plVar7 = plVar8 + 1;
    lVar4 = *plVar7;
    *(int *)plVar7 = (int)*plVar7 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar8)(plVar8);
      LOCK();
      piVar1 = (int *)((longlong)plVar8 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
  }
  return param_1;
}


=== FUN_14006e0a0 14006e0a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong * FUN_14006e0a0(longlong *param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong lVar7;
  longlong lVar8;
  longlong lVar9;
  undefined1 auStack_68 [32];
  undefined4 local_48;
  longlong *local_40;
  longlong local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_48 = 0;
  *param_1 = 0;
  param_1[1] = 0;
  local_40 = param_1;
  FUN_14006ec10(0,*param_2);
  local_48 = 1;
  lVar4 = *(longlong *)(*param_2 + 0xa8);
  for (lVar8 = *(longlong *)(*param_2 + 0xa0); lVar8 != lVar4; lVar8 = lVar8 + 0x10) {
    local_38 = 0;
    plStack_30 = (longlong *)0x0;
    FUN_14006e0a0(&local_38,lVar8);
    lVar7 = 0;
    lVar5 = param_1[1];
    lVar9 = 0;
    if (lVar5 != 0) {
      lVar7 = *param_1;
      LOCK();
      *(int *)(lVar5 + 0xc) = *(int *)(lVar5 + 0xc) + 1;
      UNLOCK();
      lVar9 = lVar5;
    }
    *(longlong *)(local_38 + 0x70) = lVar7;
    plVar6 = *(longlong **)(local_38 + 0x78);
    *(longlong *)(local_38 + 0x78) = lVar9;
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      piVar1 = (int *)((longlong)plVar6 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar6 + 8))();
      }
    }
    lVar5 = *param_1;
    plVar6 = *(longlong **)(lVar5 + 0x60);
    if (plVar6 == *(longlong **)(lVar5 + 0x68)) {
      FUN_1400207a0(lVar5 + 0x58,plVar6,&local_38);
    }
    else {
      *plVar6 = 0;
      plVar6[1] = 0;
      if (plStack_30 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_30 + 1) = (int)plStack_30[1] + 1;
        UNLOCK();
      }
      *plVar6 = local_38;
      plVar6[1] = (longlong)plStack_30;
      *(longlong *)(lVar5 + 0x60) = *(longlong *)(lVar5 + 0x60) + 0x10;
    }
    plVar6 = plStack_30;
    if (plStack_30 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_30 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_30)(plStack_30);
        LOCK();
        piVar1 = (int *)((longlong)plVar6 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
  }
  return param_1;
}


=== FUN_140075190 140075190

undefined8
FUN_140075190(longlong *param_1,longlong param_2,longlong param_3,undefined8 param_4,
             undefined8 *param_5)

{
  ushort *puVar1;
  undefined8 *puVar2;
  ushort uVar3;
  ushort uVar4;
  uint uVar5;
  int *piVar6;
  ushort *puVar7;
  bool bVar8;
  char cVar9;
  undefined8 uVar10;
  longlong lVar11;
  ulonglong uVar12;
  ushort *puVar13;
  ulonglong uVar14;
  undefined8 *puVar15;
  int *piVar16;
  ulonglong uVar17;
  uint uVar18;
  longlong lVar19;
  longlong *plVar20;
  undefined1 local_48 [32];
  
  *(undefined1 *)(param_5 + 0x1f) = 0;
  if (param_5[0x20] != param_5[0x21]) {
    param_5[0x21] = param_5[0x20];
  }
  uVar14 = 0;
  param_5[3] = param_3;
  param_5[0x2b] = 0;
  param_5[0x2e] = 0;
  *(undefined4 *)(param_5 + 0x1d) = 0;
  param_5[4] = param_4;
  param_5[0x1c] = param_2;
  param_5[5] = param_2;
  puVar15 = (undefined8 *)param_1[0x19];
  if (puVar15 == (undefined8 *)0x0) {
    if (param_1[1] != 0) {
      uVar18 = *(uint *)(param_1 + 0x12);
      uVar5 = *(uint *)(param_1 + 0x11);
      uVar12 = (ulonglong)uVar5;
      uVar17 = (ulonglong)*(uint *)((longlong)param_1 + 0x8c);
      param_5[0x1e] = *(undefined8 *)(*param_1 + 8);
      if ((ulonglong)param_5[0x14] < uVar12) {
        uVar10 = param_5[0x12];
        lVar11 = (uVar12 & 0xffffffffffffff00) + 0x100;
        param_5[0x14] = lVar11;
        lVar11 = _realloc_base(uVar10,lVar11 * 0x18);
        param_5[0x12] = lVar11;
        if (lVar11 == 0) {
          FUN_1402ad344(uVar10);
          param_5[0x14] = 0;
          param_5[0x13] = 0;
          FUN_14007a150(local_48);
                    /* WARNING: Subroutine does not return */
          FUN_14029eaf4(local_48,&DAT_1403ea858);
        }
      }
      param_5[0x13] = uVar12;
      if ((ulonglong)param_5[0x17] < uVar17) {
        FUN_1400705a0(param_5 + 0x15,uVar17);
      }
      param_5[0x16] = uVar17;
      uVar17 = (ulonglong)uVar18;
      if ((ulonglong)param_5[0x1a] < uVar17) {
        FUN_14006e7c0(param_5 + 0x18,uVar17);
      }
      param_5[0x19] = uVar17;
      puVar15 = param_5 + 3;
      if ((*(byte *)(param_5 + 0x1d) & 0x40) != 0) {
        puVar15 = param_5 + 0x1c;
      }
      param_5[1] = *puVar15;
      if (1 < uVar5) {
        uVar17 = (ulonglong)(uVar5 - 1);
        lVar11 = uVar12 * 0x18;
        do {
          lVar19 = param_5[0x12];
          lVar11 = lVar11 + -0x18;
          uVar10 = param_5[3];
          *(undefined8 *)(lVar19 + 8 + lVar11) = uVar10;
          *(undefined8 *)(lVar19 + lVar11) = uVar10;
          *(undefined4 *)(lVar19 + 0x10 + lVar11) = 0;
          uVar17 = uVar17 - 1;
        } while (uVar17 != 0);
      }
      param_5[0x1b] = 0;
      param_5[7] = 0;
      param_5[10] = 0;
      param_5[0x10] = 0;
      param_5[0xd] = 0;
      puVar7 = (ushort *)param_5[1];
      if (*(char *)(*param_1 + 0x24) == '\x01') {
LAB_140075620:
        do {
          puVar13 = (ushort *)param_5[5];
          param_5[1] = puVar13;
          if (puVar13 != puVar7) {
            uVar3 = *puVar13;
            param_5[5] = puVar13 + 1;
            if ((*(uint *)(param_1[0xf] + (ulonglong)(uVar3 >> 5) * 4) >> ((byte)uVar3 & 0x1f) & 1)
                == 0) goto LAB_140075620;
          }
          lVar11 = param_1[0x10];
          *param_5 = param_5[0x1e];
          *(ushort **)param_5[0x12] = puVar13;
          param_5[2] = lVar11;
          cVar9 = FUN_140077310(param_1,param_5);
          if (cVar9 != '\0') goto LAB_140075688;
          bVar8 = false;
        } while (puVar13 != puVar7);
      }
      else {
LAB_1400755b0:
        do {
          puVar13 = (ushort *)param_5[5];
          param_5[1] = puVar13;
          if (puVar13 != puVar7) {
            uVar3 = *puVar13;
            param_5[5] = puVar13 + 1;
            if ((*(uint *)(param_1[0xf] + (ulonglong)(uVar3 >> 5) * 4) >> ((byte)uVar3 & 0x1f) & 1)
                == 0) goto LAB_1400755b0;
          }
          lVar11 = param_1[0x10];
          *param_5 = param_5[0x1e];
          *(ushort **)param_5[0x12] = puVar13;
          param_5[2] = lVar11;
          cVar9 = FUN_1400764d0(param_1,param_5);
          if (cVar9 != '\0') goto LAB_140075688;
          bVar8 = false;
        } while (puVar13 != puVar7);
      }
      goto LAB_14007568a;
    }
  }
  else {
    uVar14 = param_3 - param_2 >> 1;
    if (*(char *)(*param_1 + 0x24) == '\x01') {
      piVar6 = (int *)*puVar15;
      uVar12 = *(ulonglong *)(puVar15[3] + 0x800);
      lVar11 = param_2;
      if (uVar12 < uVar14) {
        do {
          uVar3 = *(ushort *)(lVar11 + uVar12 * 2);
          lVar11 = lVar11 + uVar12 * 2;
          if (((uint)uVar3 == piVar6[puVar15[1] + -1]) ||
             (*(int *)(&DAT_140384470 +
                      (ulonglong)
                      (*(int *)(&DAT_140383cc0 + (ulonglong)(uVar3 >> 8) * 4) + (uint)(byte)uVar3) *
                      4) + (uint)uVar3 == piVar6[puVar15[1] + -1])) {
            piVar16 = piVar6 + puVar15[1] + -2;
            lVar19 = lVar11;
            while( true ) {
              uVar4 = *(ushort *)(lVar19 + -2);
              lVar19 = lVar19 + -2;
              if (*piVar16 !=
                  *(int *)(&DAT_140384470 +
                          (ulonglong)
                          (*(int *)(&DAT_140383cc0 + (ulonglong)(uVar4 >> 8) * 4) + (uVar4 & 0xff))
                          * 4) + (uint)uVar4) break;
              if (piVar16 == piVar6) {
                param_5[1] = lVar19;
                param_5[5] = lVar11 + 2;
                bVar8 = true;
                goto LAB_140075392;
              }
              if (lVar19 == param_2) break;
              piVar16 = piVar16 + -1;
            }
          }
          uVar12 = *(ulonglong *)(puVar15[3] + (ulonglong)(byte)uVar3 * 8);
        } while (uVar12 < (ulonglong)(param_3 - lVar11 >> 1));
      }
      bVar8 = false;
    }
    else {
      uVar12 = puVar15[7] - 1;
      puVar7 = (ushort *)puVar15[6] + uVar12;
      if (uVar12 < uVar14) {
        do {
          uVar3 = *(ushort *)(param_2 + uVar12 * 2);
          param_2 = param_2 + uVar12 * 2;
          if ((uVar3 == *puVar7) &&
             (puVar13 = puVar7 + -1, lVar11 = param_2, puVar7[-1] == *(ushort *)(param_2 + -2))) {
            do {
              if (puVar13 == (ushort *)puVar15[6]) {
                param_5[1] = lVar11 + -2;
                param_5[5] = param_2 + 2;
                bVar8 = true;
                goto LAB_140075392;
              }
              puVar1 = (ushort *)(lVar11 + -4);
              puVar13 = puVar13 + -1;
              lVar11 = lVar11 + -2;
            } while (*puVar13 == *puVar1);
          }
          uVar12 = *(ulonglong *)(puVar15[3] + ((ulonglong)uVar3 & 0xff) * 8);
        } while (uVar12 < (ulonglong)(param_3 - param_2 >> 1));
      }
      bVar8 = false;
    }
LAB_140075392:
    if (bVar8) {
      FUN_1400761d0(param_5 + 0x20,1);
      *(undefined1 *)(param_5[0x20] + 0x10) = 1;
      uVar10 = param_5[1];
      param_5[0x29] = param_5[4];
      param_5[0x23] = param_5[0x1c];
      *(undefined8 *)param_5[0x20] = uVar10;
      lVar11 = param_5[5];
      param_5[0x24] = uVar10;
      *(longlong *)(param_5[0x20] + 8) = lVar11;
      param_5[0x26] = lVar11;
      *(bool *)(param_5 + 0x25) = param_5[0x23] != param_5[0x24];
      param_5[0x27] = param_5[3];
      *(bool *)(param_5 + 0x28) = lVar11 != param_5[3];
      uVar10 = 1;
      goto LAB_1400757eb;
    }
  }
LAB_1400757e9:
  uVar10 = 0;
LAB_1400757eb:
  *(undefined1 *)(param_5 + 0x1f) = 1;
  return uVar10;
LAB_140075688:
  bVar8 = true;
LAB_14007568a:
  if (bVar8) {
    FUN_1400761d0(param_5 + 0x20,param_5[0x13]);
    uVar12 = 1;
    *(undefined1 *)(param_5[0x20] + 0x10) = 1;
    if (1 < *(uint *)(param_5 + 0x13)) {
      do {
        puVar15 = (undefined8 *)(param_5[0x12] + uVar12 * 0x18);
        puVar2 = (undefined8 *)(param_5[0x20] + uVar12 * 0x18);
        *puVar2 = *puVar15;
        puVar2[1] = puVar15[1];
        uVar18 = (int)uVar12 + 1;
        uVar12 = (ulonglong)uVar18;
        *(bool *)(puVar2 + 2) = *(int *)(puVar15 + 2) != 0;
      } while (uVar18 < *(uint *)(param_5 + 0x13));
    }
    param_5[0x29] = param_5[4];
    param_5[0x23] = param_5[0x1c];
    uVar10 = *(undefined8 *)param_5[0x12];
    *(undefined8 *)param_5[0x20] = uVar10;
    lVar11 = param_5[1];
    param_5[0x24] = uVar10;
    *(longlong *)(param_5[0x20] + 8) = lVar11;
    param_5[0x26] = lVar11;
    *(bool *)(param_5 + 0x25) = param_5[0x23] != param_5[0x24];
    param_5[0x27] = param_5[3];
    *(bool *)(param_5 + 0x28) = lVar11 != param_5[3];
    if (param_5 + 0x2a != param_1 + 0x13) {
      FUN_140075120(param_5 + 0x2a,param_1 + 0x13);
      plVar20 = param_5 + 0x2d;
      if (plVar20 != param_1 + 0x16) {
        uVar12 = param_1[0x17];
        if ((ulonglong)param_5[0x2f] < uVar12) {
          FUN_1400705a0(plVar20,uVar12);
        }
        param_5[0x2e] = uVar12;
        if (param_1[0x17] != 0) {
          do {
            *(undefined4 *)(*plVar20 + uVar14 * 4) = *(undefined4 *)(param_1[0x16] + uVar14 * 4);
            uVar14 = uVar14 + 1;
          } while (uVar14 < (ulonglong)param_1[0x17]);
        }
      }
    }
    uVar10 = 1;
    goto LAB_1400757eb;
  }
  goto LAB_1400757e9;
}


